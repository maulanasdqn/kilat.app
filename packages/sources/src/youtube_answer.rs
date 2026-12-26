use serde::Deserialize;

#[derive(Deserialize)]
pub struct ItemList<T> {
    #[serde(default = "Vec::new")]
    pub items: Vec<T>,
}

#[derive(Deserialize)]
pub struct FoundVideo {
    pub id: VideoId,
}

#[derive(Deserialize)]
pub struct VideoId {
    #[serde(rename = "videoId")]
    pub video_id: String,
}

#[derive(Deserialize)]
pub struct Video {
    pub id: String,
    pub snippet: VideoText,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoText {
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub channel_id: String,
    pub channel_title: String,
}

#[derive(Deserialize)]
pub struct Channel {
    pub id: String,
    pub statistics: ChannelCounts,
}

#[derive(Deserialize)]
pub struct ChannelCounts {
    #[serde(default, rename = "subscriberCount")]
    pub followers: Option<String>,
}

#[derive(Deserialize)]
pub struct Thread {
    pub snippet: ThreadTop,
}

#[derive(Deserialize)]
pub struct ThreadTop {
    #[serde(rename = "topLevelComment")]
    pub comment: Comment,
}

#[derive(Deserialize)]
pub struct Comment {
    pub id: String,
    pub snippet: CommentText,
}

#[derive(Deserialize)]
pub struct CommentText {
    #[serde(default, rename = "textDisplay")]
    pub text: String,
}

#[derive(Deserialize)]
pub struct FoundComment {
    pub id: String,
}
