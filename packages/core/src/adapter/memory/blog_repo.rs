use std::sync::Mutex;

use async_trait::async_trait;
use uuid::Uuid;

use super::lock;
use crate::domain::blog::{
    BlogAccess, BlogAnswer, BlogHome, BlogLink, BlogProblem, BlogRepository, BlogSite, BlogStart,
};
use crate::domain::blog_article::Article;
use crate::domain::port::Result;

#[derive(Default)]
pub struct MemoryBlogRepository {
    links: Mutex<Vec<BlogLink>>,
    starts: Mutex<Vec<BlogStart>>,
}

#[derive(Default)]
pub struct FakeBlog {
    pub articles: Mutex<Vec<(Article, bool)>>,
    pub problem: Mutex<Option<BlogProblem>>,
}

impl FakeBlog {
    pub fn set_problem(&self, problem: Option<BlogProblem>) {
        *lock(&self.problem) = problem;
    }

    pub fn list_published(&self) -> Vec<Article> {
        let rows = lock(&self.articles);
        let out = rows.iter().filter(|(_, is_out)| *is_out);
        out.map(|(article, _)| article.clone()).collect()
    }

    fn find_problem(&self) -> BlogAnswer<()> {
        lock(&self.problem).map_or(Ok(()), Err)
    }
}

#[async_trait]
impl BlogSite for FakeBlog {
    async fn find_home(&self, address: &str) -> BlogAnswer<BlogHome> {
        if address.contains("missing") {
            return Err(BlogProblem::Refused);
        }
        let home = format!("https://{address}");
        Ok(BlogHome {
            api: format!("{home}/wp-json"),
            approve_page: Some(format!("{home}/wp-admin/authorize-application.php")),
            address: home,
        })
    }

    async fn validate_login(&self, access: BlogAccess<'_>) -> BlogAnswer<()> {
        if access.login.password == "wrong" {
            return Err(BlogProblem::Login);
        }
        Ok(())
    }

    async fn save_draft(&self, _: BlogAccess<'_>, article: &Article) -> BlogAnswer<i64> {
        let mut rows = lock(&self.articles);
        rows.push((article.clone(), false));
        Ok(rows.len() as i64)
    }

    async fn publish_draft(
        &self,
        access: BlogAccess<'_>,
        (id, _): (i64, &Article),
    ) -> BlogAnswer<String> {
        self.find_problem()?;
        let place = usize::try_from(id - 1).unwrap_or_default();
        match lock(&self.articles).get_mut(place) {
            Some(row) => row.1 = true,
            None => return Err(BlogProblem::Gone),
        }
        Ok(format!("{}/?p={id}", access.home.address))
    }
}

#[async_trait]
impl BlogRepository for MemoryBlogRepository {
    async fn find_link(&self, workspace_id: Uuid) -> Result<Option<BlogLink>> {
        let rows = lock(&self.links);
        let found = rows.iter().find(|link| link.workspace_id == workspace_id);
        Ok(found.cloned())
    }

    async fn save_link(&self, link: &BlogLink) -> Result<()> {
        self.delete_link(link.workspace_id).await?;
        lock(&self.links).push(link.clone());
        Ok(())
    }

    async fn set_link_lost(&self, link: &BlogLink) -> Result<()> {
        let mut rows = lock(&self.links);
        if let Some(row) = rows.iter_mut().find(|row| row.secret == link.secret) {
            row.is_lost = true;
        }
        Ok(())
    }

    async fn delete_link(&self, workspace_id: Uuid) -> Result<()> {
        lock(&self.links).retain(|link| link.workspace_id != workspace_id);
        Ok(())
    }

    async fn save_start(&self, start: &BlogStart) -> Result<()> {
        lock(&self.starts).push(start.clone());
        Ok(())
    }

    async fn take_start(&self, key: &str) -> Result<Option<BlogStart>> {
        let mut rows = lock(&self.starts);
        let place = rows.iter().position(|start| start.key == key);
        Ok(place.map(|place| rows.remove(place)))
    }
}
