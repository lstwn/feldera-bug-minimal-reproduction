#[cfg(test)]
mod tests {
    use dbsp::{
        Runtime, indexed_zset,
        utils::{Tup2, Tup4},
    };

    #[test]
    fn test_cartesian_product() -> Result<(), dbsp::Error> {
        const STEPS: usize = 2;

        let (mut circuit, ((left_input, right_input), output)) =
            Runtime::init_circuit(4, |root_circuit| {
                let (left, left_input) =
                    root_circuit.add_input_indexed_zset::<Tup2<usize, usize>, Tup2<usize, usize>>();
                let left = left.map_index(|(_k, v)| ((), *v));

                let (right, right_input) =
                    root_circuit.add_input_indexed_zset::<Tup2<usize, usize>, Tup2<usize, usize>>();
                let right = right.map_index(|(_k, v)| ((), *v));

                let cartesian_product =
                    left.join_index(&right, |_k, Tup2(l1, l2), Tup2(r1, r2)| {
                        // Merge left and right tuples.
                        Some(((), Tup4(*l1, *l2, *r1, *r2)))
                    });

                Ok(((left_input, right_input), cartesian_product.output()))
            })?;

        let mut left_data = ([
            vec![
                Tup2(Tup2(1_usize, 1_usize), Tup2(Tup2(1_usize, 1_usize), 1_i64)),
                Tup2(Tup2(1, 1), Tup2(Tup2(1, 1), 1)), // duplicate of the above!
                Tup2(Tup2(1, 2), Tup2(Tup2(1, 2), 1)),
                Tup2(Tup2(1, 3), Tup2(Tup2(1, 3), 1)),
            ],
            vec![],
        ] as [_; STEPS])
            .into_iter();

        let mut right_data = ([
            vec![
                Tup2(Tup2(2_usize, 1_usize), Tup2(Tup2(2_usize, 1_usize), 1_i64)),
                Tup2(Tup2(2, 2), Tup2(Tup2(2, 2), 1)),
            ],
            vec![Tup2(Tup2(2, 3), Tup2(Tup2(2, 3), 1))],
        ] as [_; STEPS])
            .into_iter();

        let mut expected_outputs = ([
            indexed_zset! {() => Tup4<usize, usize, usize, usize>:
                () => { Tup4(1, 1, 2, 1) => 2 },
                () => { Tup4(1, 1, 2, 2) => 2 },
                () => { Tup4(1, 2, 2, 1) => 1 },
                () => { Tup4(1, 2, 2, 2) => 1 },
                () => { Tup4(1, 3, 2, 1) => 1 },
                () => { Tup4(1, 3, 2, 2) => 1 },
            },
            indexed_zset! {() => Tup4<usize, usize, usize, usize>:
                () => { Tup4(1, 1, 2, 3) => 2 },
                () => { Tup4(1, 2, 2, 3) => 1 },
                () => { Tup4(1, 3, 2, 3) => 1 },
            },
        ] as [_; STEPS])
            .into_iter();

        for i in 1..=STEPS {
            left_input.append(&mut left_data.next().unwrap());
            right_input.append(&mut right_data.next().unwrap());
            circuit.transaction()?;
            let result = output.consolidate();
            println!("Step {i}: {result:?}");
            assert_eq!(result, expected_outputs.next().unwrap());
        }

        Ok(())
    }
}
