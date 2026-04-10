use std::sync::Arc;

use arrow::array::{Array, Date32Array, Int64Array, StringArray};
use llkv_sql::SqlEngine;
use llkv_storage::pager::MemPager;

#[test]
fn udf_pack_executes_with_expected_results() {
    let pager = Arc::new(MemPager::default());
    let engine = SqlEngine::new(pager);

    engine
        .execute("CREATE TABLE users (id INTEGER, email TEXT, day_bucket INTEGER)")
        .expect("create table");
    engine
        .execute(
            "INSERT INTO users VALUES (1, '  USER@Example.Com  ', 19000), (2, 'alpha@test.dev', 19001), (3, NULL, NULL)",
        )
        .expect("insert rows");

    let batches = engine
        .sql(
            "SELECT normalize_email(email) AS n, starts_with_ci(normalize_email(email), 'user') AS s, date_bucket_day(day_bucket) AS d FROM users ORDER BY id",
        )
        .expect("execute udf query");

    assert_eq!(batches.len(), 1);
    let batch = &batches[0];
    assert_eq!(batch.num_rows(), 3);

    let normalized = batch
        .column(0)
        .as_any()
        .downcast_ref::<StringArray>()
        .expect("normalized email column");
    assert_eq!(normalized.value(0), "user@example.com");
    assert_eq!(normalized.value(1), "alpha@test.dev");
    assert!(normalized.is_null(2));

    let starts_with = batch
        .column(1)
        .as_any()
        .downcast_ref::<Int64Array>()
        .expect("starts_with_ci column");
    assert_eq!(starts_with.value(0), 1);
    assert_eq!(starts_with.value(1), 0);
    assert!(starts_with.is_null(2));

    let day_bucket = batch
        .column(2)
        .as_any()
        .downcast_ref::<Date32Array>()
        .expect("date_bucket_day column");
    assert_eq!(day_bucket.value(0), 19000);
    assert_eq!(day_bucket.value(1), 19001);
    assert!(day_bucket.is_null(2));
}

#[test]
fn udf_argument_validation_errors() {
    let pager = Arc::new(MemPager::default());
    let engine = SqlEngine::new(pager);

    let err = engine
        .sql("SELECT starts_with_ci('a')")
        .expect_err("arity validation should fail");

    let message = format!("{err:?}").to_ascii_lowercase();
    assert!(
        message.contains("starts_with_ci") && message.contains("expects 2"),
        "unexpected error: {err:?}"
    );
}
