use lapin::options::{BasicQosOptions, ConfirmSelectOptions, QueueDeclareOptions};
use lapin::types::{AMQPValue, FieldTable, LongLongInt, LongString, ShortString};
use lapin::{Channel, Connection, ConnectionProperties};

use super::amqp_message::{
    build_delay_queue, DEAD_LIMIT, DEAD_QUEUE, DELAY_SECONDS, JOBS_QUEUE, MAX_PRIORITY,
    VIDEOS_QUEUE,
};
use crate::domain::error::DomainError;

const MILLIS_PER_SECOND: u64 = 1000;

#[expect(clippy::needless_pass_by_value)]
pub fn map_amqp_error(err: lapin::Error) -> DomainError {
    DomainError::Upstream(format!(
        "RabbitMQ did not answer: {err}. Check AMQP_URL and the broker."
    ))
}

pub async fn open_channel(url: &str, prefetch: u16) -> Result<(Connection, Channel), DomainError> {
    let connection = Connection::connect(url, ConnectionProperties::default())
        .await
        .map_err(map_amqp_error)?;
    let channel = connection.create_channel().await.map_err(map_amqp_error)?;
    channel
        .confirm_select(ConfirmSelectOptions::default())
        .await
        .map_err(map_amqp_error)?;
    channel
        .basic_qos(prefetch, BasicQosOptions::default())
        .await
        .map_err(map_amqp_error)?;
    declare_queues(&channel).await?;
    Ok((connection, channel))
}

fn build_arguments(pairs: Vec<(&str, AMQPValue)>) -> FieldTable {
    let mut table = FieldTable::default();
    for (name, value) in pairs {
        table.insert(ShortString::from(name), value);
    }
    table
}

async fn declare_queue(
    channel: &Channel,
    name: &str,
    arguments: FieldTable,
) -> Result<(), DomainError> {
    let options = QueueDeclareOptions {
        durable: true,
        ..QueueDeclareOptions::default()
    };
    channel
        .queue_declare(ShortString::from(name), options, arguments)
        .await
        .map_err(map_amqp_error)?;
    Ok(())
}

async fn declare_queues(channel: &Channel) -> Result<(), DomainError> {
    let jobs = build_arguments(vec![(
        "x-max-priority",
        AMQPValue::from(LongLongInt::from(MAX_PRIORITY)),
    )]);
    declare_queue(channel, JOBS_QUEUE, jobs).await?;
    let dead = build_arguments(vec![(
        "x-max-length",
        AMQPValue::from(DEAD_LIMIT as LongLongInt),
    )]);
    declare_queue(channel, DEAD_QUEUE, dead).await?;
    declare_queue(channel, VIDEOS_QUEUE, FieldTable::default()).await?;
    for seconds in DELAY_SECONDS {
        let ttl = LongLongInt::try_from(seconds * MILLIS_PER_SECOND).unwrap_or(LongLongInt::MAX);
        let delay = build_arguments(vec![
            ("x-message-ttl", AMQPValue::from(ttl)),
            (
                "x-dead-letter-exchange",
                AMQPValue::from(LongString::from("")),
            ),
            (
                "x-dead-letter-routing-key",
                AMQPValue::from(LongString::from(JOBS_QUEUE)),
            ),
        ]);
        declare_queue(channel, &build_delay_queue(seconds), delay).await?;
    }
    Ok(())
}
