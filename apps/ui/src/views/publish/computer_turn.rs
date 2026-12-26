use dioxus::prelude::*;

use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::api::session::use_session;
use crate::api::video_types::VideoFile;
use crate::api::word_store::build_turn_key;
use crate::api::word_store::load_words;
use crate::api::word_store::save_words;
use crate::browser::move_to_title;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::create::ShowPostPicture;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::computer_open::load_file_ends;
use crate::views::publish::computer_open::open_site;
use crate::views::publish::computer_open::NamedFile;
use crate::views::publish::computer_open::OpenedSite;
use crate::views::publish::computer_start::ShowComputerStart;
use crate::views::publish::computer_steps::ShowComputerSteps;
use crate::views::publish::computer_words::build_file_name;
use crate::views::publish::computer_words::build_files;
use crate::views::publish::computer_words::find_site;
use crate::views::publish::done_line::ShowDoneLine;
use crate::views::publish::phone_post::ShowTurnFiles;
use crate::views::publish::phone_send::has_sent_video;
use crate::views::publish::phone_send::list_sent_files;
use crate::views::publish::place_words::use_word_turn;
use crate::views::publish::place_words::ShowLongNote;
use crate::views::publish::place_words::ShowPlaceWords;
use crate::views::video::use_post_video;

const PICTURE_END: &str = "jpg";
const VIDEO_END: &str = "mp4";

#[derive(Clone, Copy, PartialEq)]
pub struct SiteTurn {
    pub site: Signal<Option<OpenedSite>>,
    pub open: Callback<()>,
}

fn use_named_files(post: &Post, (has_video, place): (bool, PostPlace)) -> Vec<NamedFile> {
    let brand = use_session().person().map(|person| person.brand);
    let brand = brand.and_then(|brand| brand.brand_name).unwrap_or_default();
    let (paths, _) = list_sent_files(post, (has_video, Some(place)));
    let has_cards = !post.list_card_paths(Some(place)).is_empty();
    let wanted = if has_cards { Vec::new() } else { paths.clone() };
    let ends = use_resource(use_reactive!(|wanted| async move {
        load_file_ends(&wanted).await
    }));
    let mut ends = ends().unwrap_or_default();
    if has_cards {
        ends = vec![PICTURE_END.to_string(); paths.len()];
    }
    if has_sent_video(post, has_video) {
        ends = vec![VIDEO_END.to_string()];
    }
    build_files(&paths, (&ends, &build_file_name(&brand, post)))
}

fn use_site_turn(post: &Post, place: PostPlace, files: Vec<NamedFile>) -> (SiteTurn, bool) {
    let day = post.plan_time.as_ref().map(|time| time.date.clone());
    let key = build_turn_key(&post.id, (place.get_name(), &day.unwrap_or_default()));
    let mut site = use_signal(|| None);
    let stored = key.clone();
    let loaded = use_resource(use_reactive!(|stored| async move {
        site.set(load_words::<OpenedSite>(&stored).await);
    }));
    let text = post.build_place_text(place);
    let open = use_callback(move |()| {
        let is_first = site.peek().is_none();
        let saved = if is_first { files.clone() } else { Vec::new() };
        let (key, text) = (key.clone(), text.clone());
        spawn(async move {
            let opened = open_site(&text, &saved, find_site(place)).await;
            save_words(&key, &opened);
            site.set(Some(opened));
            if is_first {
                move_to_title();
            }
        });
    });
    (SiteTurn { site, open }, loaded().is_some())
}

#[component]
pub fn ShowComputerTurn(post: Post, place: PostPlace, on_change: EventHandler<Post>) -> Element {
    let file = use_post_video(post.id.clone());
    let video = file.as_ref().filter(|file| file.has_file);
    let video = video.map(|file| file.id.clone());
    let files = use_named_files(&post, (video.is_some(), place));
    let (turn, is_loaded) = use_site_turn(&post, place, files.clone());
    if !is_loaded {
        return rsx! { ShowLoadingRows {} };
    }
    rsx! {
        ShowBackLink { to: Route::Publish {}, label: "Publish" }
        ShowDoneLine { post: post.clone(), on_change }
        ShowComputerParts { post, place, file, files, turn, on_change }
    }
}

#[component]
fn ShowComputerParts(
    post: Post,
    place: PostPlace,
    file: Option<VideoFile>,
    files: Vec<NamedFile>,
    turn: SiteTurn,
    on_change: EventHandler<Post>,
) -> Element {
    let words = use_word_turn();
    let video = file.as_ref().filter(|file| file.has_file);
    let video = video.map(|file| file.id.clone());
    let opened = (turn.site)();
    rsx! {
        div { "data-turn": "computer", class: "grid items-start gap-8 md:grid-cols-[minmax(0,21.25rem)_minmax(0,1fr)] md:gap-12",
            div { class: "order-2 flex min-w-0 flex-col gap-5 md:order-1",
                ShowBigPicture { post: post.clone(), has_video: video.is_some() }
                ShowTurnFiles { post: post.clone(), place, video }
                ShowPlaceWords { post: post.clone(), place, turn: words, has_title: false, on_change }
            }
            div { class: "order-1 flex min-w-0 flex-col gap-6 md:order-2",
                if let Some(opened) = opened {
                    ShowComputerSteps { post, place, files, opened, turn, on_change }
                } else {
                    ShowLongNote { post: post.clone(), place, turn: words }
                    ShowComputerStart { post, place, file, files, words, turn, on_change }
                }
            }
        }
    }
}

#[component]
fn ShowBigPicture(post: Post, has_video: bool) -> Element {
    let has_files = has_video || post.has_shown_files();
    let Some(image) = post.product.image_source().filter(|_| !has_files) else {
        return rsx! {};
    };
    rsx! {
        ShowPostPicture { image, class: "aspect-square w-full max-w-[21.25rem]" }
    }
}
