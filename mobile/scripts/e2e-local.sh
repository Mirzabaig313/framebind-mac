#!/usr/bin/env bash
# Runs the memento-core integration tests (crates/memento-core/tests/e2e_*.rs) against a
# throwaway local backend: starts scripts/e2e-backend.ts, waits for the two lines it prints,
# runs the ignored tests with the `loopback-http` and `http-ureq` features, and always stops
# the backend.
# Extra arguments go to the test binary, e.g. `e2e-local.sh health_is_ok`.
# Needs bun and the backend's dependencies (`bun install` at the repo root).
set -euo pipefail

mobile_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ready_timeout_s=120

harness_out="$(mktemp)"
harness_pid=""

# The harness stops the server (up to 15 s) and MongoDB on SIGTERM; after 20 s it is killed.
# mongodb-memory-server's watchdog then stops mongod; its temporary directory may be left.
stop_timeout_s=20

cleanup() {
  if [ -n "$harness_pid" ] && kill -0 "$harness_pid" 2>/dev/null; then
    kill -TERM "$harness_pid" 2>/dev/null || true
    local waited=0
    while kill -0 "$harness_pid" 2>/dev/null && [ "$waited" -lt $((stop_timeout_s * 4)) ]; do
      sleep 0.25
      waited=$((waited + 1))
    done
    if kill -0 "$harness_pid" 2>/dev/null; then
      echo "e2e-local: the backend harness did not stop in ${stop_timeout_s}s; killing it" >&2
      kill -KILL "$harness_pid" 2>/dev/null || true
    fi
    wait "$harness_pid" 2>/dev/null || true
  fi
  rm -f "$harness_out"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# --no-env-file and a working directory outside the repo: no .env is read by the harness.
(cd "$(dirname "$harness_out")" &&
  DO_NOT_TRACK=1 exec bun --no-env-file "$mobile_dir/scripts/e2e-backend.ts") >"$harness_out" &
harness_pid=$!

api=""
dev_secret=""
waited=0
while [ -z "$api" ] || [ -z "$dev_secret" ]; do
  if ! kill -0 "$harness_pid" 2>/dev/null; then
    echo "e2e-local: the backend harness exited before it was ready" >&2
    exit 1
  fi
  if [ "$waited" -ge $((ready_timeout_s * 4)) ]; then
    echo "e2e-local: the backend harness was not ready after ${ready_timeout_s}s" >&2
    exit 1
  fi
  sleep 0.25
  waited=$((waited + 1))
  api="$(sed -n 's/^MEMENTO_E2E_API=//p' "$harness_out")"
  dev_secret="$(sed -n 's/^MEMENTO_E2E_DEV_SECRET=//p' "$harness_out")"
done

export MEMENTO_E2E_API="$api"
export MEMENTO_E2E_DEV_SECRET="$dev_secret"

cd "$mobile_dir"
cargo test -p memento-core --features loopback-http,http-ureq -- --ignored "$@"
