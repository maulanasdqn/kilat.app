use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        super::folders::list_folders,
        super::folders::create_folder,
        super::folders::delete_folder,
        super::folders::restore_folder,
        super::boards::find_board,
        super::boards::open_share,
        super::boards::close_share,
        super::bookmarks::list_saved,
        super::bookmarks::list_bookmarks,
        super::bookmarks::delete_bookmark,
        super::bookmarks::restore_bookmark,
        super::bookmarks::save_note,
        super::boards::added_links::read_ad_link,
        super::boards::added_ads::add_screenshot,
        super::boards::added_ads::find_added_ad,
        super::boards::added_ads::replace_ad_picture,
        super::boards::added_ads::save_ad_words,
        super::bookmark_save::save_to_last,
        super::bookmark_save::save_bookmark,
        super::boards::bookmark_versions::save_all_versions,
        super::shared::find_shared_board,
        super::shared_answers::save_like,
        super::shared_answers::save_comment,
    ),
    tags((name = "Folders", description = "Folders of saved shops, ads, and products"))
)]
pub struct BoardDoc;
