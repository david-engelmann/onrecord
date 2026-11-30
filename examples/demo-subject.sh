#!/bin/sh
# Ask the shipped demo ledger what is live on the subject deploy,
# then run the self audit. Reads examples/demo_record.jsonl only.
# Run from the repository root.
set -u
cargo build --locked --quiet || exit 2
echo "$ onrecord subject examples/demo_record.jsonl deploy"
target/debug/onrecord subject examples/demo_record.jsonl deploy
echo "exit $?"
echo "$ onrecord check examples/demo_record.jsonl"
target/debug/onrecord check examples/demo_record.jsonl
echo "exit $?"
