use std::time::Duration;

use kilat_core::domain::port::JobQueue;
use kilat_core::infrastructure::queue::amqp_message::{get_epoch_now, JOBS_QUEUE};
use kilat_core::infrastructure::queue::amqp_queue::{AmqpConfig, AmqpQueue};
use uuid::Uuid;

const WAIT_SECS: f64 = 3.0;
const DRAIN_SECS: f64 = 0.3;
const PREFETCH: u16 = 4;

async fn connect_queue() -> Option<AmqpQueue> {
    let url = std::env::var("KILAT_TEST_AMQP_URL").ok()?;
    let config = AmqpConfig {
        url,
        api_url: None,
        prefetch: PREFETCH,
        consume_queue: JOBS_QUEUE,
    };
    Some(
        AmqpQueue::connect(config)
            .await
            .expect("RabbitMQ did not connect."),
    )
}

async fn clear_queue(queue: &AmqpQueue) {
    while let Some(job_id) = queue.dequeue(DRAIN_SECS).await.expect("The drain failed.") {
        queue.ack(job_id).await.expect("The drain ack failed.");
    }
    while queue.retry_dead(100).await.expect("The dead drain failed.") > 0 {
        clear_ready_jobs(queue).await;
    }
}

async fn clear_ready_jobs(queue: &AmqpQueue) {
    while let Some(job_id) = queue.dequeue(DRAIN_SECS).await.expect("The drain failed.") {
        queue.ack(job_id).await.expect("The drain ack failed.");
    }
}

#[tokio::test]
async fn test_rabbitmq_queue() {
    let Some(cleaner) = connect_queue().await else {
        return;
    };
    clear_queue(&cleaner).await;
    drop(cleaner);
    assert_priority_and_dead().await;
    assert_scheduled_delay().await;
}

async fn assert_priority_and_dead() {
    let Some(cleaner) = connect_queue().await else {
        return;
    };
    clear_queue(&cleaner).await;
    drop(cleaner);
    let queue = connect_queue().await.expect("RabbitMQ did not connect.");
    let low = Uuid::new_v4();
    let high = Uuid::new_v4();
    queue.enqueue(low, 1).await.expect("The enqueue failed.");
    queue.enqueue(high, 9).await.expect("The enqueue failed.");
    let first = queue.dequeue(WAIT_SECS).await.expect("The dequeue failed.");
    assert_eq!(first, Some(high), "The high priority job must come first.");
    queue.ack(high).await.expect("The ack failed.");
    assert_eq!(
        queue.dequeue(WAIT_SECS).await.expect("The dequeue failed."),
        Some(low)
    );
    queue
        .move_to_dead(low)
        .await
        .expect("The dead move failed.");
    let stats = queue.queue_stats().await.expect("The stats failed.");
    assert_eq!(stats.dead, 1);
    assert_eq!(queue.retry_dead(10).await.expect("The retry failed."), 1);
    assert_eq!(
        queue.dequeue(WAIT_SECS).await.expect("The dequeue failed."),
        Some(low)
    );
    queue.ack(low).await.expect("The ack failed.");
}

async fn assert_scheduled_delay() {
    let Some(queue) = connect_queue().await else {
        return;
    };
    let job_id = Uuid::new_v4();
    queue
        .schedule(job_id, get_epoch_now() + 2.0, 5)
        .await
        .expect("The schedule failed.");
    let mut found = None;
    let started = std::time::Instant::now();
    while started.elapsed() < Duration::from_secs(12) {
        if let Some(id) = queue.dequeue(1.0).await.expect("The dequeue failed.") {
            queue.ack(id).await.expect("The ack failed.");
            if id == job_id {
                found = Some(started.elapsed());
                break;
            }
        }
    }
    let waited = found.expect("The scheduled job did not arrive.");
    assert!(
        waited >= Duration::from_secs(4),
        "The job came after {waited:?}, before the 5 second delay."
    );
}
