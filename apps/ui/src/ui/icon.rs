use dioxus::prelude::*;
use tw_merge::tw_merge;

use crate::ui::icon_shapes::list_shapes;
use crate::ui::icon_shapes::Shape;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum IconName {
    Activity,
    ArrowLeft,
    ArrowRight,
    BarChart,
    Bookmark,
    Briefcase,
    Check,
    ChevronLeft,
    ChevronRight,
    CircleAlert,
    CircleCheck,
    Compass,
    Clock,
    Copy,
    Dashboard,
    Download,
    Eye,
    ExternalLink,
    Folder,
    FolderPlus,
    EyeOff,
    Flask,
    Globe,
    Inbox,
    Key,
    ListChecks,
    Loader,
    Megaphone,
    Menu,
    Moon,
    Play,
    Refresh,
    Search,
    Server,
    ShoppingBag,
    Sliders,
    Store,
    Sun,
    Trash,
    TrendingUp,
    Users,
    X,
    Zap,
}

#[component]
pub fn ShowIcon(name: IconName, #[props(default)] class: String) -> Element {
    let merged = tw_merge!("size-4 shrink-0", &*class);
    rsx! {
        svg {
            class: "{merged}",
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            for shape in list_shapes(name) {
                ShowShapeElement { shape: *shape }
            }
        }
    }
}

#[component]
fn ShowShapeElement(shape: Shape) -> Element {
    match shape {
        Shape::Path(path) => rsx! { path { d: path } },
        Shape::Circle(center_x, center_y, radius) => rsx! {
            circle { cx: center_x, cy: center_y, r: radius }
        },
        Shape::Rect(left, top, size_x, size_y, corner) => rsx! {
            rect { x: left, y: top, width: size_x, height: size_y, rx: corner }
        },
    }
}
