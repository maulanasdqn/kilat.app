use dioxus::prelude::*;

use crate::parts::build_part;
use crate::parts::Part;
use crate::parts::ShowPart;
use crate::route::Route;
use crate::views::yes::link_page::ShowYesLink;

build_part! {
    show_yes, Part::Yes;
    YesLink { code: String, post: String } => ShowYesLink;
}
