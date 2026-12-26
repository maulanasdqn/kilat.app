use dioxus::prelude::*;

use crate::parts::build_part;
use crate::parts::Part;
use crate::parts::ShowPart;
use crate::route::Route;
use crate::views::ShowDashboard;
use crate::views::ShowWelcome;

build_part! {
    show_home, Part::Home;
    Dashboard {} => ShowDashboard;
    Welcome {} => ShowWelcome;
}
