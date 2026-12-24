use std::time::Duration;

use kilat_core::domain::marketing_port::VideoQueue;
use kilat_core::infrastructure::queue::amqp_message::VIDEOS_QUEUE;
use kilat_core::infrastructure::queue::amqp_queue::{AmqpConfig, AmqpQueue};
use uuid::Uuid;

const WAIT: Duration = Duration::from_secs(3);
const DRAIN_WAIT: Duration = Duration::from_millis(300);
const VIDEO_PREFETCH: u16 = 1;

async fn connect_queue() -> Option<AmqpQueue> {
    let url = std::env::var("KILAT_TEST_AMQP_URL").ok()?;
    let config = AmqpConfig {
        url,
        api_url: None,
        prefetch: VIDEO_PREFETCH,
        consume_queue: VIDEOS_QUEUE,
    };
    Some(
        AmqpQueue::connect(config)
            .await
            .expect("RabbitMQ did not connect."),
    )
}

async fn clear_queue(queue: &AmqpQueue) {
    while let Some(ticket) = queue
        .dequeue_video(DRAIN_WAIT)
        .await
        .expect("The drain failed.")
    {
        queue
            .ack_video(ticket.video_id)
            .await
            .expect("The drain ack failed.");
    }
}

#[tokio::test]
async fn claim_after_lost_worker() {
    let Some(cleaner) = connect_queue().await else {
        return;
    };
    clear_queue(&cleaner).await;
    drop(cleaner);
    let video_id = Uuid::new_v4();
    let first = connect_queue().await.expect("RabbitMQ did not connect.");
    first
        .enqueue_video(video_id)
        .await
        .expect("The enqueue failed.");
    let ticket = first
        .dequeue_video(WAIT)
        .await
        .expect("The dequeue failed.");
    let ticket = ticket.expect("The video did not arrive.");
    assert_eq!(ticket.video_id, video_id);
    assert!(
        !ticket.is_redelivered,
        "A new video must not be redelivered."
    );
    drop(first);
    let second = connect_queue().await.expect("RabbitMQ did not connect.");
    let again = second
        .dequeue_video(WAIT)
        .await
        .expect("The dequeue failed.");
    let again = again.expect("RabbitMQ did not send the video again.");
    assert_eq!(again.video_id, video_id);
    assert!(
        again.is_redelivered,
        "The second delivery must be redelivered."
    );
    second.ack_video(video_id).await.expect("The ack failed.");
    assert!(second
        .dequeue_video(DRAIN_WAIT)
        .await
        .expect("The dequeue failed.")
        .is_none());
}
