#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

python3 scripts/fetch_wikimedia_pageviews.py --hours "${WIKIMEDIA_HOURS:-3}"
python3 scripts/build_wikimedia_demo_sql.py --max-rows "${WIKIMEDIA_MAX_ROWS:-3000}"

cargo run -p llkv < demo-data/wikimedia/wikimedia_demo.sql
