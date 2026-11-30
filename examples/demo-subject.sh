#!/bin/sh
# Ask the shipped demo ledger what is live on the subject deploy,
# then run the self audit. Reads examples/demo_record.jsonl only.
# Run from the repository root.
set -u
echo "$ onrecord subject examples/demo_record.jsonl deploy"
cargo run --locked --quiet -- subject examples/demo_record.jsonl deploy
echo "exit $?"
echo "$ onrecord check examples/demo_record.jsonl"
cargo run --locked --quiet -- check examples/demo_record.jsonl
echo "exit $?"
