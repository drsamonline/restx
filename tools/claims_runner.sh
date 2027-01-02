#!/usr/bin/env bash
# Print "N passed" for gate-kit's claims gate: the sum of every `cargo test` result line.
set -o pipefail
out=$(cargo test 2>&1) || { echo "$out" | tail -20; exit 1; }
echo "$out" | awk '/^test result:/ {n += $4} END {print n " passed"}'
