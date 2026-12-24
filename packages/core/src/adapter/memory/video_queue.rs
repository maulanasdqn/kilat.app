use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;
use uuid::Uuid;

use super::lock;
use crate::domain::marketing_port::VideoQueue;
use crate::domain::port::Result;
use crate::domain::video::VideoTicket;

#[derive(Default)]
pub struct MemoryVideoQueue {
    waiting: Mutex<VecDeque<VideoTicket>>,
    taken: Mutex<Vec<Uuid>>,
}

impl MemoryVideoQueue {
    pub fn push_redelivered(&self, video_id: Uuid) {
        let ticket = VideoTicket {
            video_id,
            is_redelivered: true,
        };
        lock(&self.waiting).push_back(ticket);
    }

    pub fn count_unacked(&self) -> usize {
        lock(&self.taken).len()
    }

    pub fn count_waiting(&self) -> usize {
        lock(&self.waiting).len()
    }
}

#[async_trait]
impl VideoQueue for MemoryVideoQueue {
    async fn enqueue_video(&self, video_id: Uuid) -> Result<()> {
        let ticket = VideoTicket {
            video_id,
            is_redelivered: false,
        };
        lock(&self.waiting).push_back(ticket);
        Ok(())
    }

    async fn dequeue_video(&self, _: Duration) -> Result<Option<VideoTicket>> {
        let ticket = lock(&self.waiting).pop_front();
        if let Some(found) = ticket {
            lock(&self.taken).push(found.video_id);
        }
        Ok(ticket)
    }

    async fn ack_video(&self, video_id: Uuid) -> Result<()> {
        lock(&self.taken).retain(|id| *id != video_id);
        Ok(())
    }
}
