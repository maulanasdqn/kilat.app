use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum VideoStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Video {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub technique_id: Uuid,
    pub status: VideoStatus,
    pub scene: Option<String>,
    pub narration: Option<String>,
    pub caption: Option<String>,
    #[serde(skip_serializing, default)]
    pub render_task_id: Option<String>,
    pub file_name: Option<String>,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoTicket {
    pub video_id: Uuid,
    pub is_redelivered: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoScript {
    pub scene: String,
    pub narration: String,
    pub caption: String,
}

#[derive(Debug, Clone)]
pub struct RenderRequest {
    pub prompt: String,
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderState {
    Running,
    Succeeded { video_url: String },
    Failed { reason: String },
}
