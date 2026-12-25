use std::path::{Path, PathBuf};
use std::process::Stdio;

use async_trait::async_trait;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::file_brand::FileBrand;
use kilat_core::domain::port::Result;
use kilat_core::domain::scene_port::{ScenePicture, SceneRendering};
use kilat_core::infrastructure::picture_size::{build_plain_picture, PlainPicture};
use tokio::fs;
use tokio::process::Command;
use uuid::Uuid;

use crate::look_plan::{build_looks, SceneRow};
use crate::scene_cover::write_cover;
use crate::scene_graph::{build_graph, list_files, WORDS_FILE};
use crate::scene_look::SceneLook;
use crate::subtitles::build_subtitles;

pub const PICTURE_PROBLEM: &str = "kilat could not read a photo. Use a different photo.";
const VIDEO_FILE: &str = "video.mp4";
const MAX_LOG: usize = 600;
const SILENCE: &str = "anullsrc=r=44100:cl=stereo";
const ENCODING: &str = "-c:v libx264 -preset veryfast -crf 21 -threads 2 -c:a aac -b:a 96k -r 30 \
    -colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv \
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

fn build_video_call(looks: &[(SceneLook, usize)]) -> Vec<String> {
    let files = list_files(looks);
    let count = files.len();
    let mut call = Vec::new();
    for file in files {
        call.extend(["-i".to_string(), file]);
    }
    call.extend(list_words(&format!("-f lavfi -i {SILENCE}")));
    call.extend(["-filter_complex".to_string(), build_graph(looks)]);
    call.extend(list_words(&format!("-map [out] -map {count}:a -shortest")));
    call.extend(list_words(ENCODING));
    call.push(VIDEO_FILE.to_string());
    call
}

async fn read_picture(bytes: Vec<u8>) -> Result<PlainPicture> {
    let plain = tokio::task::spawn_blocking(move || build_plain_picture(&bytes)).await;
    let problem = || DomainError::InvalidInput(PICTURE_PROBLEM.to_string());
    plain.map_err(map_file_error)?.ok_or_else(problem)
}

async fn read_pictures(scenes: &[ScenePicture]) -> Result<Vec<Option<PlainPicture>>> {
    let mut pictures = Vec::new();
    for row in scenes {
        pictures.push(match row.picture.clone() {
            Some(bytes) => Some(read_picture(bytes).await?),
            None => None,
        });
    }
    Ok(pictures)
}

fn list_looks(
    (scenes, pictures): (&[ScenePicture], &[Option<PlainPicture>]),
    brand: Option<&FileBrand>,
) -> Vec<(SceneLook, usize)> {
    let rows = scenes.iter().zip(pictures).map(|(row, picture)| SceneRow {
        words: &row.scene.words,
        image_key: row.scene.image_key.as_deref(),
        shape: picture.as_ref().map(|picture| picture.shape),
    });
    let looks = build_looks(&rows.collect::<Vec<_>>(), brand);
    let seconds = scenes.iter().map(|row| row.scene.seconds);
    looks.into_iter().zip(seconds).collect()
}

async fn write_file(path: PathBuf, bytes: impl AsRef<[u8]>) -> Result<()> {
    fs::write(path, bytes).await.map_err(map_file_error)
}

async fn write_look(
    folder: &Path,
    (index, look): (usize, &SceneLook),
    picture: Option<PlainPicture>,
) -> Result<()> {
    if let Some(picture) = picture {
        write_file(folder.join(format!("photo-{index}.png")), picture.bytes).await?;
    }
    let side = look.photo.map_or(0, |photo| photo.size.0);
    let Some(cover) = look.cover else {
        return Ok(());
    };
    let bytes = write_cover(cover, (look.back, side));
    let bytes = bytes.ok_or_else(|| map_file_error("no cover"))?;
    write_file(folder.join(format!("cover-{index}.png")), bytes).await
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
}

#[async_trait]
impl SceneRendering for SceneRenderer {
    async fn render_scenes(
        &self,
        scenes: &[ScenePicture],
        brand: Option<&FileBrand>,
    ) -> Result<Vec<u8>> {
        let work = WorkFolder::create().await?;
        let folder = work.path.as_path();
        let pictures = read_pictures(scenes).await?;
        let looks = list_looks((scenes, &pictures), brand);
        for (index, ((look, _), picture)) in looks.iter().zip(pictures).enumerate() {
            write_look(folder, (index, look), picture).await?;
        }
        write_file(folder.join(WORDS_FILE), build_subtitles(&looks)).await?;
        self.run(folder, build_video_call(&looks)).await?;
        let bytes = fs::read(folder.join(VIDEO_FILE)).await;
        bytes.map_err(map_file_error)
    }
}
