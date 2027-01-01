#!/usr/bin/env bash
set -euo pipefail

KUBE_CONTEXT="${KUBE_CONTEXT:-vivobook-rke2}"
NAMESPACE="${NAMESPACE:-kilat}"
SURREAL_PORT="${SURREAL_PORT:-18100}"
FORWARD_WAIT_SECONDS=30

run_surreal() {
  curl -s -m 120 -u "root:$KILAT_TEST_SURREAL_PASS" -H "surreal-ns: kilat_test" \
    -H "Accept: application/json" -X POST --data "$1" "http://127.0.0.1:$SURREAL_PORT/sql"
}

remove_test_databases() {
  [ -n "${KILAT_TEST_SURREAL_PASS:-}" ] || return 0
  local names count=0
  names="$(run_surreal "INFO FOR NS;" | grep -oE 'run_[0-9a-f]{32}' | sort -u || true)"
  for name in $names; do
    run_surreal "REMOVE DATABASE IF EXISTS \`$name\`;" >/dev/null || true
    count=$((count + 1))
    sleep 0.1
  done
  echo "Removed $count test databases."
}

start_surreal_forward() {
  kubectl --context "$KUBE_CONTEXT" -n "$NAMESPACE" port-forward svc/surrealdb "$SURREAL_PORT:8000" >/dev/null 2>&1 &
  FORWARD_PID=$!
  trap 'remove_test_databases; kill "$FORWARD_PID" 2>/dev/null || true' EXIT
  for _ in $(seq "$FORWARD_WAIT_SECONDS"); do
    if (echo >"/dev/tcp/127.0.0.1/$SURREAL_PORT") 2>/dev/null; then
      return 0
    fi
    sleep 1
  done
  echo "The SurrealDB port-forward did not open on port $SURREAL_PORT. Check the kube context $KUBE_CONTEXT." >&2
  exit 1
}

MIN_FREE_GB="${MIN_FREE_GB:-40}"

assert_free_disk() {
  local free_gb
  free_gb="$(df -BG --output=avail / | tail -1 | tr -dc '0-9')"
  if [ "$free_gb" -lt "$MIN_FREE_GB" ]; then
    echo "The disk has ${free_gb} GB free. The limit is ${MIN_FREE_GB} GB, because a full disk pauses the cluster VMs. Free space on vivobook, then run again." >&2
    exit 1
  fi
}

assert_clean_ste() {
  local report
  report="$(ste check "$1" .)"
  echo "$report" | tail -1
  if echo "$report" | grep -E ': (warning|error) [CW][0-9]'; then
    echo "The STE $1 check found warnings or errors. Fix them before the deploy." >&2
    exit 1
  fi
}

assert_free_disk
echo "Started the UI style build."
(cd apps/ui && npm ci --no-audit --no-fund --silent && npm run --silent css:build)
echo "Started the format check."
cargo fmt --all --check
echo "Started clippy."
cargo clippy --workspace --all-targets --features kilat-core/memory -- -D warnings
cargo clippy -p kilat-ui --target wasm32-unknown-unknown -- -D warnings
echo "Started the STE checks."
assert_clean_ste prose
assert_clean_ste code
echo "Started the tests."
assert_free_disk
start_surreal_forward
KILAT_TEST_SURREAL_PASS="$(kubectl --context "$KUBE_CONTEXT" -n "$NAMESPACE" get secret kilat-env -o jsonpath='{.data.SURREAL_PASS}' | base64 -d)"
export KILAT_TEST_SURREAL_PASS
export KILAT_TEST_SURREAL_URL="ws://127.0.0.1:$SURREAL_PORT"
unset KILAT_TEST_AMQP_URL
cargo test --workspace --no-fail-fast
echo "Finished all checks."
