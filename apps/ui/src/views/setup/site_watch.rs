use dioxus::prelude::ReadableExt;

use crate::api::brand_types::Brand;
use crate::api::client::fetch_json;
use crate::browser::wait_for_millis;
use crate::views::account::attempt::Problem;
use crate::views::setup::state::Setup;

const POLL_MILLIS: u32 = 2_000;

pub async fn wait_for_site(setup: Setup) -> Result<(), Problem> {
    loop {
        let brand = setup.brand.peek().clone();
        let Some(read) = brand.and_then(|row| row.site_read) else {
            return Ok(());
        };
        if let Some(problem) = read.problem {
            return Err(Problem::build(problem, ""));
        }
        if !read.is_running {
            return Ok(());
        }
        wait_for_millis(POLL_MILLIS).await;
        let brand = fetch_json::<Brand>("/brand").await?;
        setup.open(brand);
    }
}
