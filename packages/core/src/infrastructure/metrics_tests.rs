use super::*;

#[test]
fn snapshot_reflects_updates() {
    let collector = MetricsCollector::new();
    collector.jobs_processed.fetch_add(5, Ordering::Relaxed);
    collector.cache_hits.fetch_add(3, Ordering::Relaxed);
    collector.cache_misses.fetch_add(2, Ordering::Relaxed);
    collector.record_job_completed(150);

    let snap = collector.snapshot();
    assert_eq!(snap.jobs_processed, 6);
    assert_eq!(snap.cache_hits, 3);
    assert_eq!(snap.cache_misses, 2);
    assert_eq!(snap.scrape_total_ms, 150);
}

#[test]
fn metrics_serializes() {
    let collector = MetricsCollector::new();
    collector.jobs_processed.fetch_add(10, Ordering::Relaxed);
    let snap = collector.snapshot();
    let json = serde_json::to_value(&snap).unwrap();
    assert_eq!(json["jobs_processed"], 10);
    assert_eq!(json["cache_hits"], 0);
}
