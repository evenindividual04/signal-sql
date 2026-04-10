# Signal SQL

`signal-sql` is an Arrow-native SQL engine for telemetry, event, and observability data. It focuses on composable execution layers, custom scalar UDF coverage, and measurable performance on real public datasets.

This repository was originally based on `jzombie/rust-llkv`, but the public story is now analytics-first: query landed Parquet, validate custom UDFs, and keep the application path reproducible for interviews.

## What It Does

- Executes SQL over an Arrow-based runtime and storage stack.
- Supports transactional behavior and a modular planner/executor pipeline.
- Includes custom scalar UDFs for practical SQL coverage:
  - `normalize_email(text) -> text`
  - `starts_with_ci(text, text) -> int64 (0/1)`
  - `date_bucket_day(int/date-like) -> date32`
- Includes benchmark and profiling artifacts for UDF-heavy workloads.

## Workspace Layout

High-level crates by responsibility:

- `llkv-sql`: SQL entrypoint (`SqlEngine`), parser preprocessing, UDF integration.
- `llkv-plan`, `llkv-expr`: planning and expression modeling.
- `llkv-executor`, `llkv-compute`, `llkv-aggregate`, `llkv-join`: execution operators.
- `llkv-runtime`, `llkv-transaction`: runtime session/transaction orchestration.
- `llkv-storage`, `llkv-table`, `llkv-column-map`: storage and table metadata.

## Problem Solved

`signal-sql` gives you a small SQL engine you can point at public datasets or Parquet landed by `pulse-ingest`, then exercise custom scalar UDFs without changing the internal crate layout.

## Architecture

- `llkv-sql` is the query entrypoint and UDF integration layer.
- `llkv-plan` and `llkv-expr` handle logical planning and expression modeling.
- `llkv-executor`, `llkv-compute`, `llkv-aggregate`, and `llkv-join` execute queries.
- `llkv-runtime`, `llkv-transaction`, `llkv-storage`, and `llkv-table` provide runtime, catalog, and storage plumbing.

## Quick Start

### 1) Build and focused tests

```bash
cargo check -p llkv -p llkv-sql
cargo test -p llkv-sql udf_integration_tests -- --nocapture
```

### 2) Run SQL from stdin

```bash
echo "SELECT 42 AS answer;" | cargo run -p llkv
```

## Real-World Application: Wikimedia Pageviews Analytics

This application path uses recent Wikimedia hourly pageview dumps and generates runnable SQL for `signal-sql`.

### 1) Fetch recent hourly files

```bash
python3 scripts/fetch_wikimedia_pageviews.py --hours 3
```

### 2) Build SQL load + query script

```bash
python3 scripts/build_wikimedia_demo_sql.py --max-rows 3000
```

### 3) Execute in `signal-sql`

```bash
cargo run -p llkv < demo-data/wikimedia/wikimedia_demo.sql
```

This script creates a `wikimedia_pageviews` table, inserts dataset rows, and runs:

- top-project aggregation
- prefix filtering with `starts_with_ci`
- day bucketing with `date_bucket_day`
- normalization demo via `normalize_email` on enrichment field
- hourly delta analysis

The reusable query pack also lives at [demos/ai_observability.sql](demos/ai_observability.sql).

## Resume-Ready Proof

Capture these outputs after one run:

- query throughput from the existing benchmark script
- p50 and p95 latency from the benchmark report
- one table result showing the `starts_with_ci` filter
- one table result showing `date_bucket_day`
- one table result showing `normalize_email`

## Performance Evidence (Project-1 UDF Track)

Measured on the same machine/workload (`rows=8000, warmup=5, iterations=25`):

| Scenario | Throughput (q/s) | p50 latency (ms) | p95 latency (ms) |
|---|---:|---:|---:|
| Baseline | 44.793 | 22.245 | 22.688 |
| Optimized | 47.357 | 21.096 | 21.311 |

Supporting artifacts:

- `dev-docs/project1-perf-report.md`
- `scripts/bench_project1.sh`

## Cross-Project Positioning

`signal-sql` and [pulse-ingest](../pulse-ingest/README.md) are complementary:

- `pulse-ingest` lands public replay data into Parquet.
- `signal-sql` runs analytical SQL and custom UDF coverage over landed data.

Both repos are independently runnable and demoable, and the end-to-end loop is documented in [pulse-ingest/docs/end_to_end_replay_to_sql.md](../pulse-ingest/docs/end_to_end_replay_to_sql.md).

## License

See `LICENSE`.
