#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${ROOT_DIR}/target/project1-bench"
mkdir -p "${OUT_DIR}"

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo is not available on PATH" >&2
  exit 1
fi

LABEL="${1:-baseline}"
ROWS="${BENCH_ROWS:-30000}"
WARMUP="${BENCH_WARMUP:-8}"
ITERATIONS="${BENCH_ITERATIONS:-60}"
FLAME_ITERATIONS="${BENCH_FLAME_ITERATIONS:-20}"

METRICS_FILE="${OUT_DIR}/${LABEL}_metrics.txt"
FLAMEGRAPH_FILE="${OUT_DIR}/${LABEL}_udf_flamegraph.svg"

echo "Running Project 1 benchmark label=${LABEL} rows=${ROWS} warmup=${WARMUP} iterations=${ITERATIONS}"

# Correctness gate for the UDF pack.
cargo test -p llkv-sql udf_pack_executes_with_expected_results -- --nocapture \
  | tee "${OUT_DIR}/${LABEL}_udf_test_output.txt"

# End-to-end timing for representative UDF-heavy query workload.
cargo run -p llkv-sql --release --example udf_perf_workload -- \
  --rows "${ROWS}" \
  --warmup "${WARMUP}" \
  --iterations "${ITERATIONS}" \
  | tee "${METRICS_FILE}"

# Optional flamegraph capture for UDF-heavy query path.
if command -v cargo-flamegraph >/dev/null 2>&1; then
  cargo flamegraph -p llkv-sql --release --example udf_perf_workload --output "${FLAMEGRAPH_FILE}" -- \
    --rows "${ROWS}" \
    --warmup 2 \
    --iterations "${FLAME_ITERATIONS}" \
    >/dev/null || {
      echo "cargo-flamegraph failed (likely missing profiler backend such as macOS xctrace); metrics are still valid" \
        | tee -a "${OUT_DIR}/flamegraph_skipped.txt"
    }
else
  echo "cargo-flamegraph not installed; skipping flamegraph generation" | tee "${OUT_DIR}/flamegraph_skipped.txt"
fi

echo "Project 1 benchmark artifacts written to: ${OUT_DIR}"
echo "Metrics file: ${METRICS_FILE}"
