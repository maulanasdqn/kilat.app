use std::sync::Arc;

use async_trait::async_trait;
use object_store::aws::AmazonS3Builder;
use object_store::path::Path;
use object_store::{
    Attribute, Attributes, GetOptions, ObjectStore, ObjectStoreExt, PutOptions, PutPayload,
};

use crate::domain::error::DomainError;
use crate::domain::media::MediaObject;
use crate::domain::media_port::MediaStore;
use crate::domain::port::Result;

#[derive(Debug, Clone)]
pub struct S3Config {
    pub endpoint: String,
    pub bucket: String,
    pub region: String,
    pub access_key: String,
    pub secret_key: String,
}

pub struct S3MediaStore {
    store: Arc<dyn ObjectStore>,
}

#[expect(clippy::needless_pass_by_value)]
fn map_store_error(err: object_store::Error) -> DomainError {
    DomainError::Upstream(format!(
        "The S3 store did not answer: {err}. Check S3_ENDPOINT and the keys."
    ))
}

impl S3MediaStore {
    pub fn connect(config: &S3Config) -> Result<Self> {
        let store = AmazonS3Builder::new()
            .with_endpoint(&config.endpoint)
            .with_bucket_name(&config.bucket)
            .with_region(&config.region)
            .with_access_key_id(&config.access_key)
            .with_secret_access_key(&config.secret_key)
            .with_allow_http(true)
            .with_virtual_hosted_style_request(false)
            .build()
            .map_err(map_store_error)?;
        Ok(Self {
            store: Arc::new(store),
        })
    }
}

#[async_trait]
impl MediaStore for S3MediaStore {
    async fn save_object(&self, key: &str, object: &MediaObject) -> Result<()> {
        let mut attributes = Attributes::new();
        attributes.insert(Attribute::ContentType, object.content_type.clone().into());
        let options = PutOptions {
            attributes,
            ..PutOptions::default()
        };
        let payload = PutPayload::from(object.bytes.clone());
        self.store
            .put_opts(&Path::from(key), payload, options)
            .await
            .map_err(map_store_error)?;
        Ok(())
    }

    async fn find_object(&self, key: &str) -> Result<Option<MediaObject>> {
        let answer = match self
            .store
            .get_opts(&Path::from(key), GetOptions::default())
            .await
        {
            Ok(answer) => answer,
            Err(object_store::Error::NotFound { .. }) => return Ok(None),
            Err(err) => return Err(map_store_error(err)),
        };
        let content_type = answer
            .attributes
            .get(&Attribute::ContentType)
            .map(|value| value.as_ref().to_string())
            .unwrap_or_default();
        let bytes = answer.bytes().await.map_err(map_store_error)?;
        Ok(Some(MediaObject {
            bytes: bytes.to_vec(),
            content_type,
        }))
    }

    async fn delete_object(&self, key: &str) -> Result<()> {
        match self.store.delete(&Path::from(key)).await {
            Ok(()) | Err(object_store::Error::NotFound { .. }) => Ok(()),
            Err(err) => Err(map_store_error(err)),
        }
    }

    async fn find_size(&self, key: &str) -> Result<Option<u64>> {
        match self.store.head(&Path::from(key)).await {
            Ok(facts) => Ok(Some(facts.size)),
            Err(object_store::Error::NotFound { .. }) => Ok(None),
            Err(err) => Err(map_store_error(err)),
        }
    }
}
