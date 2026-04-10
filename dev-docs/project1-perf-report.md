# Project 1 Performance Report (UDF + SQL Coverage)

## Environment
- Machine: Apple Silicon macOS laptop
- Rust toolchain: `rustc 1.94.1`
- Date: 2026-04-09

## Workload
- Query set: `normalize_email`, `starts_with_ci`, `date_bucket_day` over `users` fixture
- Commands:
  - `BENCH_ROWS=8000 BENCH_WARMUP=5 BENCH_ITERATIONS=25 BENCH_FLAME_ITERATIONS=8 ./scripts/bench_project1.sh baseline`
  - `BENCH_ROWS=8000 BENCH_WARMUP=5 BENCH_ITERATIONS=25 BENCH_FLAME_ITERATIONS=8 ./scripts/bench_project1.sh optimized`

## Metrics
| Scenario | Throughput (q/s) | p50 latency (ms) | p95 latency (ms) |
|---|---:|---:|---:|
| Baseline (before optimization) | 44.793 | 22.245 | 22.688 |
| Optimized (after optimization) | 47.357 | 21.096 | 21.311 |

## Profile Analysis
- Profiling method used: `samply record -- ./target/release/examples/udf_perf_workload --rows 8000 --warmup 5 --iterations 25`
- Baseline hotspot: `llkv_compute::eval::ScalarEvaluator::evaluate_value` with repeated string allocations via `to_ascii_lowercase`.
- Optimization applied: replaced `starts_with_ci` lowercase-allocation path with ASCII case-insensitive prefix comparison without creating lowercase copies.
- Post-optimization: throughput improved by ~5.7% and p50/p95 latency reduced by ~5%.

## Notes
- `cargo-flamegraph` was installed successfully but SVG generation was blocked on macOS without full Xcode (`xctrace` unavailable under Command Line Tools only).
- Samply profile output is the accepted function-level profiling evidence for this environment.
