use std::path::{Path, PathBuf};
use std::process::Stdio;

use async_trait::async_trait;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::port::Result;
use kilat_core::domain::scene_port::{ScenePicture, SceneRendering};
use kilat_core::infrastructure::picture_size::build_plain_picture;
use tokio::fs;
use tokio::process::Command;
use uuid::Uuid;

use crate::subtitles::build_subtitles;

const PICTURE_PROBLEM: &str = "kilat could not read a photo. Use a different photo.";
const WORDS_FILE: &str = "words.ass";
const VIDEO_FILE: &str = "video.mp4";
const MAX_LOG: usize = 600;
const PICTURE_FILTER: &str = "split[a][b];\
    [a]scale=1296:2304:force_original_aspect_ratio=increase,crop=1296:2304,gblur=sigma=40,\
    eq=brightness=-0.15[back];\
    [b]scale=1296:2304:force_original_aspect_ratio=decrease[front];\
    [back][front]overlay=(W-w)/2:(H-h)/2,setsar=1";
const EMPTY_PICTURE: &str = "color=c=0x141414:s=1296x2304";
const PATHS: [(&str, &str); 4] = [("P", "Q"), ("1-P", "1-Q"), ("P", "1-Q"), ("1-P", "Q")];
const SILENCE: &str = "anullsrc=r=44100:cl=stereo";
const ENCODING: &str = "-c:v libx264 -preset veryfast -crf 21 -threads 2 -c:a aac -b:a 96k \
    -movflags +faststart";

pub struct SceneRenderer {
    program: PathBuf,
}

struct WorkFolder {
    path: PathBuf,
}

impl WorkFolder {
    async fn create() -> Result<Self> {
        let path = std::env::temp_dir().join(format!("kilat-video-{}", Uuid::new_v4()));
        fs::create_dir(&path).await.map_err(map_file_error)?;
        Ok(Self { path })
    }
}

impl Drop for WorkFolder {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.path) {
            tracing::warn!(%error, "A folder of a video stays on the disk.");
        }
    }
}

fn map_file_error(error: impl std::fmt::Display) -> DomainError {
    DomainError::Internal(anyhow::anyhow!("The video file failed: {error}."))
}

fn list_words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split_whitespace().map(str::to_string)
}

fn build_move(index: usize, seconds: usize) -> String {
    let (across, down) = PATHS[index % PATHS.len()];
    let part = format!("(t/{seconds})");
    let across = across.replace('P', &part);
    let down = down.replace('Q', &format!("(0.25+{part}/2)"));
    format!("[{index}:v]crop=1080:1920:x='(iw-ow)*({across})':y='(ih-oh)*({down})'[v{index}];")
}

fn build_join(scenes: &[ScenePicture]) -> String {
    let (mut moves, mut inputs) = (String::new(), String::new());
    for (index, row) in scenes.iter().enumerate() {
        moves.push_str(&build_move(index, row.scene.seconds));
        inputs = format!("{inputs}[v{index}]");
    }
    let count = scenes.len();
    format!("{moves}{inputs}concat=n={count}:v=1[all];[all]ass={WORDS_FILE},format=yuv420p[out]")
}

fn build_video_call(scenes: &[ScenePicture]) -> Vec<String> {
    let mut call = Vec::new();
    for (index, row) in scenes.iter().enumerate() {
        let input = format!(
            "-loop 1 -framerate 30 -t {} -i scene-{index}.png",
            row.scene.seconds
        );
        call.extend(list_words(&input));
    }
    let count = scenes.len();
    call.extend(list_words(&format!("-f lavfi -i {SILENCE}")));
    call.extend(["-filter_complex".to_string(), build_join(scenes)]);
    call.extend(list_words(&format!("-map [out] -map {count}:a -shortest")));
    call.extend(list_words(ENCODING));
    call.push(VIDEO_FILE.to_string());
    call
}

impl SceneRenderer {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
        }
    }

    pub async fn has_program(&self) -> bool {
        let mut command = Command::new(&self.program);
        command.arg("-version").stdout(Stdio::null());
        command.stderr(Stdio::null());
        command.status().await.is_ok_and(|status| status.success())
    }

    async fn run(&self, folder: &Path, call: Vec<String>) -> Result<()> {
        let mut command = Command::new(&self.program);
        command.current_dir(folder).kill_on_drop(true);
        command.stdin(Stdio::null());
        command.args(["-nostdin", "-y", "-v", "error"]).args(call);
        let output = command.output().await.map_err(map_file_error)?;
        if output.status.success() {
            return Ok(());
        }
        let log = String::from_utf8_lossy(&output.stderr);
        Err(map_file_error(
            log.chars().take(MAX_LOG).collect::<String>(),
        ))
    }

    async fn write_picture(
        &self,
        folder: &Path,
        (index, picture): (usize, Option<Vec<u8>>),
    ) -> Result<()> {
        let mut call = match picture {
            Some(bytes) => {
                let build = move || build_plain_picture(&bytes);
                let plain = tokio::task::spawn_blocking(build).await;
                let problem = || DomainError::InvalidInput(PICTURE_PROBLEM.to_string());
                let plain = plain.map_err(map_file_error)?.ok_or_else(problem)?;
                let name = format!("photo-{index}.png");
                let saved = fs::write(folder.join(&name), plain).await;
                saved.map_err(map_file_error)?;
                let mut call = list_words(&format!("-i {name}")).collect::<Vec<String>>();
                call.extend(["-filter_complex".to_string(), PICTURE_FILTER.to_string()]);
                call
            }
            None => list_words(&format!("-f lavfi -i {EMPTY_PICTURE}")).collect(),
        };
        call.extend(list_words(&format!("-frames:v 1 scene-{index}.png")));
        self.run(folder, call).await
    }
}

#[async_trait]
impl SceneRendering for SceneRenderer {
    async fn render_scenes(&self, scenes: &[ScenePicture]) -> Result<Vec<u8>> {
        let work = WorkFolder::create().await?;
        let folder = work.path.as_path();
        for (index, row) in scenes.iter().enumerate() {
            self.write_picture(folder, (index, row.picture.clone()))
                .await?;
        }
        let words = build_subtitles(scenes.iter().map(|row| &row.scene));
        let saved = fs::write(folder.join(WORDS_FILE), words).await;
        saved.map_err(map_file_error)?;
        self.run(folder, build_video_call(scenes)).await?;
        let bytes = fs::read(folder.join(VIDEO_FILE)).await;
        bytes.map_err(map_file_error)
    }
}
