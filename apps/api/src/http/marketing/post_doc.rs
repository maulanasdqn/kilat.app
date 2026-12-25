use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        super::posts::list_posts,
        super::post_groups::list_post_group,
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
        super::post_videos::read_post_video,
        super::post_videos::save_post_video,
        super::video_words::save_video_claim,
        super::video_words::load_post_words,
        super::video_words::save_own_words,
        super::video_looks::build_video_looks,
        super::video_files::start_video_file,
        super::video_files::read_video_file,
        super::video_state::save_video_seen,
        super::video_state::find_video_state,
        super::video_news::list_video_news,
        super::post_claims::save_used,
        super::post_plans::save_plan,
        super::post_plans::delete_plan,
        super::post_review::read_review,
        super::post_review::save_reviewed_plan,
        super::post_waiting::list_waiting,
        super::post_plans::save_posted,
        super::post_plans::read_calendar,
        super::post_week::read_week,
        super::post_week::save_zone,
    ),
    tags((name = "Posts", description = "Posts that kilat writes for the product of a workspace"))
)]
pub struct PostDoc;
