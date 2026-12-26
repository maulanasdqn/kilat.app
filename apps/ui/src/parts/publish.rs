use dioxus::prelude::*;

use crate::parts::build_part;
use crate::parts::Part;
use crate::parts::ShowPart;
use crate::route::Route;
use crate::views::publish::ShowLateDays;
use crate::views::publish::ShowLateList;
use crate::views::publish::ShowMorePlaces;
use crate::views::publish::ShowPhonePost;
use crate::views::publish::ShowPlaces;
use crate::views::publish::ShowPlanned;
use crate::views::publish::ShowPublish;
use crate::views::publish::ShowReview;
use crate::views::week::weekly::ShowWeekly;
use crate::views::week::ShowWeekIdeas;
use crate::views::week::ShowWeekWriting;
use crate::views::yes::ShowAskedPosts;
use crate::views::ShowReminders;
use crate::views::ShowWaiting;

build_part! {
    show_publish, Part::Publish;
    Publish {} => ShowPublish;
    Waiting {} => ShowWaiting;
    Review {} => ShowReview;
    WeekIdeas {} => ShowWeekIdeas;
    WeekWriting {} => ShowWeekWriting;
    Weekly {} => ShowWeekly;
    AskedPosts {} => ShowAskedPosts;
    LateDays {} => ShowLateDays;
    LateList {} => ShowLateList;
    PhonePost { id: String } => ShowPhonePost;
    Places { id: String } => ShowPlaces;
    Planned { id: String } => ShowPlanned;
    MorePlaces { id: String } => ShowMorePlaces;
    Reminders { post: String } => ShowReminders;
}
