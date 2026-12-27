use kilat_core::domain::brand_facts::FactTurn;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::left_match::LeftOut;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostFacts;
use uuid::Uuid;

use crate::http::AppState;

pub async fn build_turn_facts(
    state: &AppState,
    (workspace_id, post): (Uuid, &Post),
    (facts, left_out): (PostFacts, &[String]),
) -> Result<PostFacts, DomainError> {
    if facts.facts_of_the_brand.is_empty() && facts.way_to_buy.is_none() {
        return Ok(facts);
    }
    let posts = &state.marketing.posts.find_service()?.posts;
    let others = posts.list_posts(workspace_id).await?;
    let times: Vec<_> = others.iter().map(|other| other.created_at).collect();
    let batch = posts.find_batch(workspace_id).await?;
    let turn = FactTurn::build(post, &times, batch.as_ref());
    Ok(facts.build_turn(turn, LeftOut::build(left_out, &post.language)))
}
