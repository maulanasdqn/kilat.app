use std::sync::Arc;

use anyhow::{Context, Result};
use kilat_api::http::marketing::blog_state::BlogState;
use kilat_core::adapter::surreal::{SurrealBlogRepository, SurrealPostRepository, SurrealStore};
use kilat_core::adapter::wordpress::{OpenWeb, WordpressSite};
use kilat_core::application::blog_service::{BlogParts, BlogService};
use kilat_core::domain::media_port::MediaStore;
use kilat_core::infrastructure::secret_box::SecretBox;

use crate::get_env_or;

pub fn build_open_web() -> Result<OpenWeb> {
    let has_local = get_env_or("BLOG_LOCAL", "false")
        .parse()
        .context("BLOG_LOCAL must be true or false")?;
    Ok(OpenWeb { has_local })
}

pub fn build_blog_state(store: &SurrealStore, media: &Arc<dyn MediaStore>) -> Result<BlogState> {
    let key = get_env_or("BLOG_KEY", "");
    if key.is_empty() {
        return Ok(BlogState::new(None));
    }
    let parts = BlogParts {
        links: Arc::new(SurrealBlogRepository::new(store.clone())),
        posts: Arc::new(SurrealPostRepository::new(store.clone())),
        media: media.clone(),
        site: Arc::new(WordpressSite::new(build_open_web()?)),
        vault: SecretBox::new(&key)?,
    };
    Ok(BlogState::new(Some(Arc::new(BlogService::new(parts)))))
}
