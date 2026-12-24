use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        super::posts::list_posts,
        super::posts::get_post,
        super::posts::get_allowance,
        super::posts::read_ad_reasons,
        super::post_create::create_post,
        super::post_products::list_own_products,
        super::post_pictures::save_picture,
        super::post_edits::save_post_words,
        super::post_edits::create_change,
        super::post_edits::restore_words,
        super::post_edits::delete_post,
        super::post_prices::read_post_price,
        super::post_claims::save_claim,
        super::post_claims::save_used,
    ),
    tags((name = "Posts", description = "Posts that kilat writes for the product of a workspace"))
)]
pub struct PostDoc;
