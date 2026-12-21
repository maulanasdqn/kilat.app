#!/bin/bash
set -e

GREEN='\033[32m'
CYAN='\033[36m'
YELLOW='\033[33m'
RED='\033[31m'
BOLD='\033[1m'
NC='\033[0m'

LOG_DIR="/tmp/kilat-logs"
mkdir -p "$LOG_DIR"

cleanup() {
  echo -e "\n${YELLOW}Shutting down all services...${NC}"
  kill $API_PID $WORKER_PID $UI_PID 2>/dev/null
  wait 2>/dev/null
  echo -e "${GREEN}All services stopped.${NC}"
}
trap cleanup EXIT INT TERM

echo -e "${BOLD}${CYAN}"
echo "  ╔═══════════════════════════════════════════╗"
echo "  ║         KILAT.APP PLATFORM                ║"
echo "  ║     Starting all services...               ║"
echo "  ╚═══════════════════════════════════════════╝"
echo -e "${NC}"

# ── Check infrastructure ────────────────────────────
echo -e "${YELLOW}Checking infrastructure...${NC}"
pg_isready -h localhost -q 2>/dev/null || { echo -e "${RED}PostgreSQL not running!${NC}"; exit 1; }
redis-cli ping -q 2>/dev/null || { echo -e "${RED}Redis not running!${NC}"; exit 1; }
echo -e "${GREEN}  PostgreSQL ✓  Redis ✓${NC}"

# ── Env defaults ────────────────────────────────────
export DATABASE_URL="${DATABASE_URL:-postgres://kilat:kilat@localhost:5432/kilat}"
export API_ADMIN_KEY="${API_ADMIN_KEY:-sk_admin_test}"
export PROXY_PASS="${PROXY_PASS:-test_secret}"
export REDIS_URL="${REDIS_URL:-redis://localhost:6379}"
export RUST_LOG="${RUST_LOG:-info}"

DIR="$(cd "$(dirname "$0")" && pwd)"

# ── 1. kilat.app API (:3002) ──────────────────────
echo -e "${CYAN}[1/3] kilat.app API :3002${NC}"
cd "$DIR"
DATABASE_URL="$DATABASE_URL" \
API_ADMIN_KEY="$API_ADMIN_KEY" \
PROXY_PASS="$PROXY_PASS" \
REDIS_URL="$REDIS_URL" \
API_LISTEN="0.0.0.0:3002" \
RUST_LOG="kilat=$RUST_LOG" \
LOG_FORMAT="text" \
CACHE_TTL_SECS="${CACHE_TTL_SECS:-300}" \
./target/release/kilat-api > "$LOG_DIR/kilat-api.log" 2>&1 &
API_PID=$!
echo -e "  ${GREEN}PID $API_PID${NC}"

# ── 2. kilat.app Worker ───────────────────────────
echo -e "${CYAN}[2/3] kilat.app Worker${NC}"
DATABASE_URL="$DATABASE_URL" \
PROXY_PASS="$PROXY_PASS" \
REDIS_URL="$REDIS_URL" \
WORKER_CONCURRENCY="${WORKER_CONCURRENCY:-4}" \
RUST_LOG="kilat=$RUST_LOG" \
LOG_FORMAT="text" \
CACHE_TTL_SECS="${CACHE_TTL_SECS:-300}" \
DOMAIN_MAX_RPM="${DOMAIN_MAX_RPM:-120}" \
./target/release/kilat-worker > "$LOG_DIR/kilat-worker.log" 2>&1 &
WORKER_PID=$!
echo -e "  ${GREEN}PID $WORKER_PID${NC}"

# ── 3. Dashboard UI (native) ─────────────────────
echo -e "${CYAN}[3/3] Dashboard UI (native)${NC}"
cd "$DIR"
./target/release/kilat-ui > "$LOG_DIR/ui.log" 2>&1 &
UI_PID=$!
echo -e "  ${GREEN}PID $UI_PID${NC}"

# ── Wait & verify ──────────────────────────────────
sleep 3

echo ""
echo -e "${BOLD}${CYAN}═══ Service Status ═══${NC}"

check() {
  local name=$1 url=$2
  local code=$(curl -s -o /dev/null -w '%{http_code}' "$url" 2>/dev/null || echo "000")
  if [ "$code" = "200" ]; then
    echo -e "  ${GREEN}✓ $name${NC}"
  else
    echo -e "  ${RED}✗ $name (HTTP $code)${NC}"
  fi
}

check "kilat.app   :3002" "http://localhost:3002/api/v1/health"

echo ""
echo -e "${BOLD}${GREEN}  ▸ Dashboard:  kilat-ui (native window)${NC}"
echo -e "${BOLD}${GREEN}  ▸ API:        http://localhost:3002/api/v1${NC}"
echo -e "${BOLD}${GREEN}  ▸ Admin Key:  $API_ADMIN_KEY${NC}"
echo ""
echo -e "${YELLOW}Logs: $LOG_DIR/${NC}"
echo -e "${YELLOW}Press Ctrl+C to stop all services${NC}"
echo ""

wait
