#!/usr/bin/env bash
# Runs every check at low priority, side by side where they are independent.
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

isolated() {
    timeout 60 nice -n 19 dbus-run-session --config-file=tests/support/dbus.conf -- "$@"
}

browser() {
    isolated node tests/browser.mjs
}

conversation() {
    isolated node tests/conversation.mjs
}

reflexes() {
    isolated node tests/reflexes.mjs
}

tasks() {
    isolated node tests/tasks.mjs
}

sight() {
    isolated node tests/sight.mjs
}

providers() {
    isolated node tests/providers.mjs
}

freshness() {
    isolated node tests/freshness.mjs
}

shell() {
    isolated tests/support/shell-session.sh node tests/shell.mjs
}

watch() {
    isolated tests/support/shell-session.sh node tests/watch.mjs
}

screens() {
    SECOND_MONITOR=1024x768 isolated tests/support/shell-session.sh node tests/screens.mjs
}

windows() {
    isolated tests/support/shell-session.sh node tests/windows.mjs
}

steps() {
    isolated tests/support/shell-session.sh node tests/steps.mjs
}

arriving() {
    isolated tests/support/shell-session.sh node tests/arriving.mjs
}

talk() {
    isolated tests/support/shell-session.sh node tests/talk.mjs
}

aiming() {
    isolated tests/support/shell-session.sh node tests/aiming.mjs
}

drawing() {
    isolated tests/support/shell-session.sh node tests/drawing.mjs
}

judge() {
    isolated tests/support/shell-session.sh node tests/judge.mjs
}

staying() {
    DOCK=1 isolated tests/support/shell-session.sh node tests/staying.mjs
}

setup() {
    isolated tests/support/shell-session.sh node tests/setup.mjs
}

controls() {
    SOUND=1 isolated tests/support/shell-session.sh node tests/controls.mjs
}

status=0

# Runs the given checks at the same time, then prints their output in order.
together() {
    local check jobs=()
    for check in "$@"; do
        "$check" >"$logs/$check" 2>&1 & jobs+=($!)
    done
    for job in "${jobs[@]}"; do wait "$job" || status=1; done
    for check in "$@"; do echo "== $check"; cat "$logs/$check"; done
}

together lint core
[ "$status" = 0 ] && together browser conversation providers reflexes tasks sight freshness shell watch screens windows steps arriving talk aiming drawing judge staying setup controls

[ "$status" = 0 ] && echo "All checks passed" || echo "Checks failed"
exit "$status"
