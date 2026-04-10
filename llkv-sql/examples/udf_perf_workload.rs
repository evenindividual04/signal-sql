use std::sync::Arc;
use std::time::Instant;

use llkv_sql::SqlEngine;
use llkv_storage::pager::MemPager;

#[derive(Debug, Clone, Copy)]
struct Config {
    rows: usize,
    warmup: usize,
    iterations: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            rows: 20_000,
            warmup: 5,
            iterations: 50,
        }
    }
}

fn parse_config() -> Config {
    let mut config = Config::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--rows" => {
                if let Some(value) = args.next() {
                    config.rows = value.parse().unwrap_or(config.rows);
                }
            }
            "--warmup" => {
                if let Some(value) = args.next() {
                    config.warmup = value.parse().unwrap_or(config.warmup);
                }
            }
            "--iterations" => {
                if let Some(value) = args.next() {
                    config.iterations = value.parse().unwrap_or(config.iterations);
                }
            }
            _ => {}
        }
    }
    config
}

fn percentile(sorted_ms: &[f64], percentile: f64) -> f64 {
    if sorted_ms.is_empty() {
        return 0.0;
    }
    let clamped = percentile.clamp(0.0, 1.0);
    let idx = ((sorted_ms.len() - 1) as f64 * clamped).round() as usize;
    sorted_ms[idx]
}

fn main() {
    let config = parse_config();
    let engine = SqlEngine::new(Arc::new(MemPager::default()));

    engine
        .execute("CREATE TABLE users (id INT PRIMARY KEY, email TEXT, day_bucket INT);")
        .expect("create table users");

    let mut id = 1usize;
    let batch_size = 500usize;
    while id <= config.rows {
        let mut values = String::new();
        for _ in 0..batch_size {
            if id > config.rows {
                break;
            }
            if !values.is_empty() {
                values.push_str(", ");
            }
            let day_bucket = 19_500 + (id % 365) as i64;
            values.push_str(&format!(
                "({}, '  USER{}@Example.COM  ', {})",
                id, id, day_bucket
            ));
            id += 1;
        }
        let insert_sql = format!("INSERT INTO users (id, email, day_bucket) VALUES {values};");
        engine.execute(&insert_sql).expect("insert users batch");
    }

    let query = "SELECT \
        normalize_email(email) AS normalized_email, \
        starts_with_ci(normalize_email(email), 'user') AS has_prefix, \
        date_bucket_day(day_bucket) AS day_bucket_date \
        FROM users \
        WHERE starts_with_ci(normalize_email(email), 'user') = 1 \
        ORDER BY id DESC \
        LIMIT 1000";

    for _ in 0..config.warmup {
        let _ = engine.sql(query).expect("warmup query execution");
    }

    let mut latencies_ms = Vec::with_capacity(config.iterations);
    let wall_start = Instant::now();
    for _ in 0..config.iterations {
        let run_start = Instant::now();
        let batches = engine.sql(query).expect("benchmark query execution");
        let _rows: usize = batches.iter().map(|batch| batch.num_rows()).sum();
        latencies_ms.push(run_start.elapsed().as_secs_f64() * 1000.0);
    }
    let total_s = wall_start.elapsed().as_secs_f64();

    latencies_ms.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p50_ms = percentile(&latencies_ms, 0.50);
    let p95_ms = percentile(&latencies_ms, 0.95);
    let throughput_qps = if total_s > 0.0 {
        config.iterations as f64 / total_s
    } else {
        0.0
    };

    println!("rows={}", config.rows);
    println!("warmup={}", config.warmup);
    println!("iterations={}", config.iterations);
    println!("throughput_qps={throughput_qps:.3}");
    println!("p50_ms={p50_ms:.3}");
    println!("p95_ms={p95_ms:.3}");
}
