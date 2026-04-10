-- Signal SQL AI observability query pack
--
-- Assumes a table with the Wikimedia application shape:
--   wikimedia_pageviews(project, page_title, views, bytes_served, day_bucket, hour_bucket, identity_email)
-- The same UDFs are used as they would be for telemetry or observability work.

-- 1) Top projects by total views
SELECT project, SUM(views) AS total_views
FROM wikimedia_pageviews
GROUP BY project
ORDER BY total_views DESC
LIMIT 10;

-- 2) Case-insensitive prefix filtering + daily buckets
SELECT project, date_bucket_day(day_bucket) AS day_key, SUM(views) AS prefix_views
FROM wikimedia_pageviews
WHERE starts_with_ci(project, 'en') = 1
GROUP BY project, date_bucket_day(day_bucket)
ORDER BY prefix_views DESC
LIMIT 20;

-- 3) Normalized identity values for enrichment paths
SELECT project, normalize_email(identity_email) AS normalized_identity, COUNT(*) AS rows_per_identity
FROM wikimedia_pageviews
GROUP BY project, normalize_email(identity_email)
ORDER BY rows_per_identity DESC
LIMIT 20;

-- 4) Hour-over-hour deltas for trend analysis
WITH hourly AS (
  SELECT project, hour_bucket, SUM(views) AS hour_views
  FROM wikimedia_pageviews
  GROUP BY project, hour_bucket
)
SELECT h1.project, h1.hour_bucket, h1.hour_views, (h1.hour_views - h0.hour_views) AS delta_views
FROM hourly h1
LEFT JOIN hourly h0
  ON h0.project = h1.project
 AND h0.hour_bucket = h1.hour_bucket - 1
ORDER BY delta_views DESC NULLS LAST
LIMIT 20;
