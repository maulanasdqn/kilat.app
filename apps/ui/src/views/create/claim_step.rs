use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::ui::sheet::use_step_watch;
use crate::views::create::claim::ShowClaimCheck;

#[component]
pub fn ShowClaimStep(
    post: Post,
    on_change: EventHandler<Post>,
    on_edit: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    use_step_watch(on_close);
    rsx! { ShowClaimCheck { post, on_change, on_edit, on_close } }
}
