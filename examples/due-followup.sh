#!/bin/sh
# Follow-ups with due dates. Record two commitments with --due, list what
# is due by a date, close one by superseding it with its outcome, and list
# again. Run from the repository root with
#
#     sh examples/due-followup.sh
#
# Record writes happen only inside a temporary directory. The cargo
# build writes its artifacts under the usual target directory. The output
# captured from a real run is committed beside this script as due-followup.out.
set -u
cargo build --locked --quiet || exit 2
bin="${CARGO_TARGET_DIR:-$(pwd)/target}/debug/onrecord"
case "$bin" in /*) ;; *) bin="$(pwd)/$bin" ;; esac
root="$(pwd)"
tmp="$(mktemp -d)" || exit 2
cd "$tmp" || exit 2

echo '$ onrecord add record.jsonl --text "Renew the TLS certificate" --asserter agent-ops --at 2026-01-01T09:00:00Z --evidence ticket:OPS-12 --subject tls --due 2026-02-01'
renew="$("$bin" add record.jsonl --text "Renew the TLS certificate" \
  --asserter agent-ops --at 2026-01-01T09:00:00Z --evidence ticket:OPS-12 \
  --subject tls --due 2026-02-01)" || exit 2
echo "$renew"

echo '$ onrecord add record.jsonl --text "Rotate the API key" --asserter agent-ops --at 2026-01-01T09:05:00Z --evidence ticket:OPS-13 --subject keys --due 2026-03-01'
"$bin" add record.jsonl --text "Rotate the API key" \
  --asserter agent-ops --at 2026-01-01T09:05:00Z --evidence ticket:OPS-13 \
  --subject keys --due 2026-03-01 || exit 2

echo '$ onrecord due record.jsonl 2026-02-15'
"$bin" due record.jsonl 2026-02-15
echo "exit $?"

echo "\$ onrecord add record.jsonl --text \"TLS certificate renewed\" --asserter agent-ops --at 2026-01-20T09:00:00Z --evidence ticket:OPS-12 --supersedes $renew --subject tls"
"$bin" add record.jsonl --text "TLS certificate renewed" \
  --asserter agent-ops --at 2026-01-20T09:00:00Z --evidence ticket:OPS-12 \
  --supersedes "$renew" --subject tls || exit 2

echo '$ onrecord due record.jsonl 2026-02-15'
"$bin" due record.jsonl 2026-02-15
echo "exit $?"

echo '$ onrecord due record.jsonl 2026-03-01'
"$bin" due record.jsonl 2026-03-01
echo "exit $?"

echo '$ onrecord check record.jsonl'
"$bin" check record.jsonl
echo "exit $?"

cd "$root" && rm -rf "$tmp"
