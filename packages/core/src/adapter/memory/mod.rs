mod account_repo;
mod ad_version;
mod advertiser_list;
mod ask_repo;
mod batch_repo;
mod billing_repo;
mod blog_repo;
mod bookmark_repo;
mod brand_repo;
mod brand_wait_repo;
mod credit_repo;
mod currency_list;
mod delivery_repo;
mod device_repo;
mod email_change_repo;
mod folder_repo;
mod found_words;
mod image_index;
mod left_account_repo;
mod mail_choice_repo;
mod mailer;
mod marketing_repo;
mod media_store;
mod move_repo;
mod own_brand_repo;
mod own_question_repo;
mod phone_repo;
mod post_repo;
mod product_page;
mod question_repo;
mod removed_brand_repo;
mod result_repo;
mod row_page;
mod scene_repo;
mod search_repo;
mod second_step_repo;
mod shop_repo;
mod shop_summary;
mod team_repo;
mod video_file_repo;
mod video_queue;
mod video_repo;
mod weekly_repo;

pub use account_repo::MemoryAccountRepository;
pub use ask_repo::MemoryAskRepository;
pub use billing_repo::MemoryBillingRepository;
pub use blog_repo::{FakeBlog, MemoryBlogRepository};
pub use brand_repo::MemoryBrandRepository;
pub use credit_repo::MemoryCreditRepository;
pub use folder_repo::MemoryFolderRepository;
pub use mailer::MemoryMailer;
pub use marketing_repo::MemoryMarketingRepository;
pub use media_store::MemoryMediaStore;
pub use move_repo::MemoryMoveRepository;
pub use own_question_repo::MemoryOwnQuestionRepository;
pub use post_repo::MemoryPostRepository;
pub use question_repo::MemoryQuestionRepository;
pub use scene_repo::MemorySceneRepository;
pub use search_repo::MemorySearchRepository;
pub use shop_repo::MemoryShopRepository;
pub use video_queue::MemoryVideoQueue;
pub use video_repo::MemoryVideoRepository;

use std::sync::{Mutex, MutexGuard, PoisonError};

fn lock<T>(rows: &Mutex<T>) -> MutexGuard<'_, T> {
    rows.lock().unwrap_or_else(PoisonError::into_inner)
}
