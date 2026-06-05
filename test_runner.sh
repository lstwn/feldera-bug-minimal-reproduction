#!/bin/bash

# Check if the first parameter is a valid positive integer
if ! [[ "$1" =~ ^[0-9]+$ ]] || [ "$1" -eq 0 ]; then
    echo "Usage: $0 <number_of_runs>"
    echo "Please provide a valid number greater than 0."
    exit 1
fi

TOTAL_RUNS=$1
SUCCESS_COUNT=0
FAILURE_COUNT=0

echo "Starting $TOTAL_RUNS test runs..."
echo "---------------------------------"

for ((i=1; i<=TOTAL_RUNS; i++)); do
    echo "Run $i of $TOTAL_RUNS..."

    # Run the command
    if cargo test test_cartesian_product -- --nocapture; then
        echo "-> Run $i: SUCCESS"
        ((SUCCESS_COUNT++))
    else
        echo "-> Run $i: FAILED"
        ((FAILURE_COUNT++))
    fi
    echo "---------------------------------"
done

# Print final metrics
echo "========== SUMMARY =========="
echo "Total Runs : $TOTAL_RUNS"
echo "Successes  : $SUCCESS_COUNT"
echo "Failures   : $FAILURE_COUNT"
echo "============================="
