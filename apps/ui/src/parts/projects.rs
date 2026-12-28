use dioxus::prelude::*;

use crate::parts::build_part;
use crate::parts::Part;
use crate::parts::ShowPart;
use crate::route::Route;
use crate::views::projects::BoardFilter;
use crate::views::projects::ShowEmails;
use crate::views::projects::ShowNewProject;
use crate::views::projects::ShowProject;
use crate::views::projects::ShowProjects;
use crate::views::projects::ShowStatuses;

build_part! {
    show_projects, Part::Projects;
    Projects {} => ShowProjects;
    NewProject {} => ShowNewProject;
    Project { id: String, filter: BoardFilter } => ShowProject;
    ProjectStatuses { id: String } => ShowStatuses;
    ProjectEmails { id: String } => ShowEmails;
}
