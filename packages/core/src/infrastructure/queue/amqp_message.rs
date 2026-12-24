use uuid::Uuid;

pub const JOBS_QUEUE: &str = "kilat.jobs";
pub const DEAD_QUEUE: &str = "kilat.jobs.dead";
pub const VIDEOS_QUEUE: &str = "kilat.videos";
pub const DELAY_PREFIX: &str = "kilat.jobs.delay.";
pub const DELAY_SECONDS: [u64; 7] = [5, 30, 120, 300, 600, 900, 3600];
pub const MAX_PRIORITY: u8 = 10;
pub const DEAD_LIMIT: i64 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JobMessage {
    pub job_id: Uuid,
    pub run_at: Option<f64>,
}

pub fn build_delay_queue(seconds: u64) -> String {
    format!("{DELAY_PREFIX}{seconds}")
}

pub fn find_delay_seconds(delay: f64) -> u64 {
    DELAY_SECONDS
        .iter()
        .copied()
        .find(|seconds| *seconds as f64 >= delay)
        .unwrap_or(DELAY_SECONDS[DELAY_SECONDS.len() - 1])
}

pub fn to_priority(priority: i16) -> u8 {
    u8::try_from(priority.clamp(0, i16::from(MAX_PRIORITY))).unwrap_or_default()
}

pub fn build_body(message: JobMessage) -> String {
    match message.run_at {
        Some(run_at) => format!("{} {run_at}", message.job_id),
        None => message.job_id.to_string(),
    }
}

pub fn read_body(body: &[u8]) -> Option<JobMessage> {
    let text = std::str::from_utf8(body).ok()?;
    let mut parts = text.split_whitespace();
    let job_id = parts.next()?.parse().ok()?;
    let run_at = parts.next().and_then(|part| part.parse().ok());
    Some(JobMessage { job_id, run_at })
}

pub fn get_epoch_now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

#[cfg(test)]
#[path = "amqp_message_tests.rs"]
mod tests;
