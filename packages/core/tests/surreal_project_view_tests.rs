#![allow(clippy::unwrap_used)]

mod brand_world;

use brand_world::BrandWorld;
use kilat_core::adapter::surreal::SurrealFolderRepository;
use kilat_core::domain::project_view::{ProjectView, ProjectViewRepository};
use uuid::Uuid;

#[tokio::test]
async fn hold_view_of_person() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let projects = SurrealFolderRepository::new(world.store.clone());
    let (id, one, two) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let find = |person| projects.find_view(id, person);
    assert_eq!(find(one).await.unwrap(), ProjectView::Board);
    for view in [ProjectView::List, ProjectView::Board, ProjectView::List] {
        projects.save_view((id, one), view).await.unwrap();
        assert_eq!(find(one).await.unwrap(), view);
    }
    assert_eq!(find(two).await.unwrap(), ProjectView::Board);
}
