use async_trait::async_trait;
use reqwest::header::{HeaderValue, ACCEPT, CONTENT_TYPE, LOCATION};
use reqwest::Method;
use url::Url;

use super::wordpress::{OpenWeb, WebCall};
use crate::domain::error::DomainError;
use crate::domain::media::MediaObject;
use crate::domain::media_port::PictureSource;
use crate::domain::port::Result;

const MAX_HOPS: usize = 4;
const PICTURE_TYPES: &str = "image/jpeg,image/png,image/webp";

pub struct WebPictures {
    web: OpenWeb,
}

fn build_error(url: &str) -> DomainError {
    DomainError::Upstream(format!("The picture {url} did not download."))
}

impl WebPictures {
    pub fn new(web: OpenWeb) -> Self {
        Self { web }
    }

    async fn load_picture(&self, address: &str) -> Option<MediaObject> {
        let mut url = Url::parse(address).ok()?;
        for _ in 0..MAX_HOPS {
            let mut call = WebCall::new(Method::GET, url.clone());
            let types = HeaderValue::from_static(PICTURE_TYPES);
            call.headers.insert(ACCEPT, types);
            let answer = self.web.send(call).await.ok()?;
            let read_header = |name| answer.headers.get(name)?.to_str().ok();
            if answer.status.is_redirection() {
                url = url.join(read_header(LOCATION)?).ok()?;
                continue;
            }
            return answer.status.is_success().then(|| MediaObject {
                content_type: read_header(CONTENT_TYPE).unwrap_or_default().to_string(),
                bytes: answer.body,
            });
        }
        None
    }
}

#[async_trait]
impl PictureSource for WebPictures {
    fn can_read(&self, url: &str) -> bool {
        Url::parse(url).is_ok_and(|url| self.web.is_open_url(&url))
    }

    async fn fetch_picture(&self, url: &str) -> Result<MediaObject> {
        let found = self.load_picture(url).await;
        found.ok_or_else(|| build_error(url))
    }
}

#[cfg(test)]
#[path = "web_picture_tests.rs"]
mod tests;
