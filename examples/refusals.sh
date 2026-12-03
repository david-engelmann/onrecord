#!/bin/sh
# What the store refuses to write. Add a claim and supersede it, then try
# a second supersession of the same claim (a fork), a claim with no
# evidence, and a claim with a timestamp that is not ISO 8601. Each is
# refused with exit 1 and the record keeps its two lines. Run from the
# repository root with
#
#     sh examples/refusals.sh
#
# Record writes happen only inside a temporary directory. The cargo
# build writes its artifacts under the usual target directory. The output
# captured from a real run is committed beside this script as refusals.out.
set -u
cargo build --locked --quiet || exit 2
bin="${CARGO_TARGET_DIR:-$(pwd)/target}/debug/onrecord"
case "$bin" in /*) ;; *) bin="$(pwd)/$bin" ;; esac
root="$(pwd)"
tmp="$(mktemp -d)" || exit 2
cd "$tmp" || exit 2

echo '$ onrecord add record.jsonl --text "The user prefers tea" --asserter agent-a --at 2026-01-01T09:00:00Z --evidence message:m-1 --subject drink'
first="$("$bin" add record.jsonl --text "The user prefers tea" \
  --asserter agent-a --at 2026-01-01T09:00:00Z --evidence message:m-1 \
  --subject drink)" || exit 2
echo "$first"

echo "\$ onrecord add record.jsonl --text \"The user prefers coffee\" --asserter agent-a --at 2026-01-05T09:00:00Z --evidence message:m-4 --supersedes $first --subject drink"
"$bin" add record.jsonl --text "The user prefers coffee" \
  --asserter agent-a --at 2026-01-05T09:00:00Z --evidence message:m-4 \
  --supersedes "$first" --subject drink || exit 2

echo "\$ onrecord add record.jsonl --text \"The user prefers water\" --asserter agent-b --at 2026-01-06T09:00:00Z --evidence message:m-5 --supersedes $first --subject drink"
"$bin" add record.jsonl --text "The user prefers water" \
  --asserter agent-b --at 2026-01-06T09:00:00Z --evidence message:m-5 \
  --supersedes "$first" --subject drink
echo "exit $?"

echo '$ onrecord add record.jsonl --text "The user is in Berlin" --asserter agent-b --at 2026-01-06T09:00:00Z'
"$bin" add record.jsonl --text "The user is in Berlin" \
  --asserter agent-b --at 2026-01-06T09:00:00Z
echo "exit $?"

echo '$ onrecord add record.jsonl --text "The user is in Berlin" --asserter agent-b --at yesterday --evidence message:m-6'
"$bin" add record.jsonl --text "The user is in Berlin" \
  --asserter agent-b --at yesterday --evidence message:m-6
echo "exit $?"

echo '$ wc -l < record.jsonl'
wc -l < record.jsonl | tr -d ' '
echo '$ onrecord check record.jsonl'
"$bin" check record.jsonl
echo "exit $?"

cd "$root" && rm -rf "$tmp"
