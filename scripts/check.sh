#!/usr/bin/env bash
# Runs every check. Lint and tests run side by side at low priority.
set -uo pipefail
cd "$(dirname "$0")/.."

logs=$(mktemp -d)
trap 'rm -rf "$logs"' EXIT

lint() {
    cargo fmt --check &&
        CARGO_TARGET_DIR=target/clippy nice -n 19 cargo clippy -q -j 2 --all-targets -- -D warnings
}

core() {
    nice -n 19 cargo test -q -j 2 && nice -n 19 cargo build -q -j 2
}

browser() {
    timeout 60 nice -n 19 dbus-run-session --config-file=tests/dbus.conf -- node tests/browser/run.mjs
}

lint >"$logs/lint" 2>&1 & lint_job=$!
{ core && browser; } >"$logs/tests" 2>&1 & tests_job=$!

status=0
wait "$lint_job" || status=1
wait "$tests_job" || status=1
cat "$logs/lint" "$logs/tests"
[ "$status" = 0 ] && echo "All checks passed" || echo "Checks failed"
exit "$status"
