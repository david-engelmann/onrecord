#!/bin/sh
# Append a claim, supersede it, read the chain back, ask the subject,
# run the self audit, then corrupt one line and audit again.
# Run from the repository root. Record writes happen only inside a
# temporary directory. The cargo build writes its artifacts under the
# usual target directory.
set -u
cargo build --locked --quiet || exit 2
bin="${CARGO_TARGET_DIR:-$(pwd)/target}/debug/onrecord"
case "$bin" in /*) ;; *) bin="$(pwd)/$bin" ;; esac
root="$(pwd)"
tmp="$(mktemp -d)" || exit 2
cd "$tmp" || exit 2

echo '$ onrecord add record.jsonl --text "The staging deploy is broken" --asserter agent-a --at 2026-01-01T09:00:00Z --evidence trace:run-17 --subject deploy'
first="$("$bin" add record.jsonl --text "The staging deploy is broken" \
  --asserter agent-a --at 2026-01-01T09:00:00Z --evidence trace:run-17 \
  --subject deploy)"
echo "$first"

echo "\$ onrecord add record.jsonl --text \"The staging deploy is fixed\" --asserter agent-b --at 2026-01-02T09:00:00Z --evidence trace:run-19 --supersedes $first --subject deploy"
second="$("$bin" add record.jsonl --text "The staging deploy is fixed" \
  --asserter agent-b --at 2026-01-02T09:00:00Z --evidence trace:run-19 \
  --supersedes "$first" --subject deploy)"
echo "$second"

echo "\$ onrecord get record.jsonl $second"
"$bin" get record.jsonl "$second"
echo "exit $?"

echo '$ onrecord subject record.jsonl deploy'
"$bin" subject record.jsonl deploy
echo "exit $?"

echo '$ onrecord check record.jsonl'
"$bin" check record.jsonl
echo "exit $?"

echo "$ sed -i.bak 's/is broken/was fine/' record.jsonl"
sed -i.bak 's/is broken/was fine/' record.jsonl
rm -f record.jsonl.bak

echo '$ onrecord check record.jsonl'
"$bin" check record.jsonl
echo "exit $?"

cd "$root" && rm -rf "$tmp"
