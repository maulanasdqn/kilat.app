use crate::ui::icon::IconName;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Path(&'static str),
    Circle(f32, f32, f32),
    Rect(f32, f32, f32, f32, f32),
}

use Shape::Circle;
use Shape::Path;
use Shape::Rect;

pub fn list_shapes(name: IconName) -> &'static [Shape] {
    find_navigation_shapes(name)
        .or_else(|| find_status_shapes(name))
        .or_else(|| find_work_shapes(name))
        .or_else(|| find_tool_shapes(name))
        .or_else(|| find_media_shapes(name))
        .unwrap_or_default()
}

fn find_navigation_shapes(name: IconName) -> Option<&'static [Shape]> {
    let shapes: &'static [Shape] = match name {
        IconName::ArrowLeft => &[Path("m12 19-7-7 7-7"), Path("M19 12H5")],
        IconName::ArrowRight => &[Path("M5 12h14"), Path("m12 5 7 7-7 7")],
        IconName::ChevronLeft => &[Path("m15 18-6-6 6-6")],
        IconName::ChevronRight => &[Path("m9 18 6-6-6-6")],
        IconName::Home => &[
            Path("M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"),
            Path("M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"),
        ],
        IconName::Compass => &[
            Circle(12.0, 12.0, 10.0),
            Path("m16.24 7.76-1.804 5.411a2 2 0 0 1-1.265 1.265L7.76 16.24l1.804-5.411a2 2 0 0 1 1.265-1.265z"),
        ],
        IconName::Globe => &[
            Circle(12.0, 12.0, 10.0),
            Path("M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"),
            Path("M2 12h20"),
        ],
        IconName::ExternalLink => &[
            Path("M15 3h6v6"),
            Path("M10 14 21 3"),
            Path("M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"),
        ],
        IconName::Search => &[Circle(11.0, 11.0, 8.0), Path("m21 21-4.3-4.3")],
        IconName::X => &[Path("M18 6 6 18"), Path("m6 6 12 12")],
        IconName::Plus => &[Path("M5 12h14"), Path("M12 5v14")],
        IconName::SquarePlus => &[
            Rect(3.0, 3.0, 18.0, 18.0, 2.0),
            Path("M8 12h8"),
            Path("M12 8v8"),
        ],
        _ => return None,
    };
    Some(shapes)
}

fn find_status_shapes(name: IconName) -> Option<&'static [Shape]> {
    let shapes: &'static [Shape] = match name {
        IconName::Activity => &[Path("M22 12h-4l-3 9L9 3l-3 9H2")],
        IconName::Check => &[Path("M20 6 9 17l-5-5")],
        IconName::CircleAlert => &[Circle(12.0, 12.0, 10.0), Path("M12 8v4"), Path("M12 16h.01")],
        IconName::CircleCheck => &[Circle(12.0, 12.0, 10.0), Path("m9 12 2 2 4-4")],
        IconName::Clock => &[Circle(12.0, 12.0, 10.0), Path("M12 6v6l4 2")],
        IconName::Loader => &[Path("M21 12a9 9 0 1 1-6.22-8.56")],
        IconName::Eye => &[Path("M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7Z"), Circle(12.0, 12.0, 3.0)],
        IconName::EyeOff => &[
            Path("M9.88 9.88a3 3 0 1 0 4.24 4.24"),
            Path("M10.73 5.08A10.43 10.43 0 0 1 12 5c7 0 10 7 10 7a13.16 13.16 0 0 1-1.67 2.68"),
            Path("M6.61 6.61A13.53 13.53 0 0 0 2 12s3 7 10 7a9.74 9.74 0 0 0 5.39-1.61"),
            Path("m2 2 20 20"),
        ],
        IconName::Sun => &[Circle(12.0, 12.0, 4.0), Path("M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41")],
        IconName::Moon => &[Path("M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z")],
        IconName::Zap => &[Path("M13 2 3 14h9l-1 8 10-12h-9l1-8z")],
        IconName::Refresh => &[
            Path("M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"),
            Path("M21 3v5h-5"),
            Path("M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"),
            Path("M8 16H3v5"),
        ],
        IconName::BarChart => &[Path("M3 3v18h18"), Path("M18 17V9"), Path("M13 17V5"), Path("M8 17v-3")],
        _ => return None,
    };
    Some(shapes)
}

fn find_work_shapes(name: IconName) -> Option<&'static [Shape]> {
    let shapes: &'static [Shape] = match name {
        IconName::Briefcase => &[
            Path("M16 20V4a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v16"),
            Rect(2.0, 6.0, 20.0, 14.0, 2.0),
        ],
        IconName::Calendar => &[
            Path("M8 2v4"),
            Path("M16 2v4"),
            Rect(3.0, 4.0, 18.0, 18.0, 2.0),
            Path("M3 10h18"),
        ],
        IconName::Inbox => &[
            Path("M22 12h-6l-2 3h-4l-2-3H2"),
            Path("M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"),
        ],
        IconName::ListChecks => &[
            Path("m3 17 2 2 4-4"),
            Path("m3 7 2 2 4-4"),
            Path("M13 6h8"),
            Path("M13 12h8"),
            Path("M13 18h8"),
        ],
        IconName::Users => &[
            Path("M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"),
            Circle(9.0, 7.0, 4.0),
            Path("M22 21v-2a4 4 0 0 0-3-3.87"),
            Path("M16 3.13a4 4 0 0 1 0 7.75"),
        ],
        IconName::Bookmark => &[Path("m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z")],
        _ => return None,
    };
    Some(shapes)
}

fn find_tool_shapes(name: IconName) -> Option<&'static [Shape]> {
    let shapes: &'static [Shape] = match name {
        IconName::Copy => &[
            Rect(8.0, 8.0, 14.0, 14.0, 2.0),
            Path("M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"),
        ],
        IconName::Flask => &[
            Path("M10 2v7.53a2 2 0 0 1-.21.9L4.72 20.55a1 1 0 0 0 .9 1.45h12.76a1 1 0 0 0 .9-1.45l-5.07-10.13A2 2 0 0 1 14 9.53V2"),
            Path("M8.5 2h7"),
            Path("M7 16h10"),
        ],
        IconName::Key => &[
            Path("m15.5 7.5 2.3 2.3a1 1 0 0 0 1.4 0l2.1-2.1a1 1 0 0 0 0-1.4L19 4"),
            Path("m21 2-9.6 9.6"),
            Circle(7.5, 15.5, 5.5),
        ],
        IconName::Server => &[
            Rect(2.0, 2.0, 20.0, 8.0, 2.0),
            Rect(2.0, 14.0, 20.0, 8.0, 2.0),
            Path("M6 6h.01"),
            Path("M6 18h.01"),
        ],
        IconName::Share => &[
            Path("M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"),
            Path("m16 6-4-4-4 4"),
            Path("M12 2v13"),
        ],
        IconName::Download => &[
            Path("M12 15V3"),
            Path("M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"),
            Path("m7 10 5 5 5-5"),
        ],
        _ => return None,
    };
    Some(shapes)
}

fn find_media_shapes(name: IconName) -> Option<&'static [Shape]> {
    let shapes: &'static [Shape] = match name {
        IconName::Play => &[Path("M6 3 20 12 6 21 6 3z")],
        IconName::Image => &[
            Path("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z"),
            Circle(9.0, 9.0, 2.0),
            Path("m21 15-3.1-3.1a2 2 0 0 0-2.8 0L6 21"),
        ],
        IconName::Megaphone => &[
            Path("m3 11 18-5v12L3 14v-3z"),
            Path("M11.6 16.8a3 3 0 1 1-5.8-1.6"),
        ],
        IconName::Store => &[
            Path("m2 7 4.41-4.41A2 2 0 0 1 7.83 2h8.34a2 2 0 0 1 1.42.59L22 7"),
            Path("M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"),
            Path("M15 22v-4a2 2 0 0 0-2-2h-2a2 2 0 0 0-2 2v4"),
            Path("M2 7h20"),
            Path("M22 7v3a2 2 0 0 1-2 2 2.7 2.7 0 0 1-1.59-.63.7.7 0 0 0-.82 0A2.7 2.7 0 0 1 16 12a2.7 2.7 0 0 1-1.59-.63.7.7 0 0 0-.82 0A2.7 2.7 0 0 1 12 12a2.7 2.7 0 0 1-1.59-.63.7.7 0 0 0-.82 0A2.7 2.7 0 0 1 8 12a2.7 2.7 0 0 1-1.59-.63.7.7 0 0 0-.82 0A2.7 2.7 0 0 1 4 12a2 2 0 0 1-2-2V7"),
        ],
        IconName::Columns => &[
            Rect(3.0, 3.0, 18.0, 18.0, 2.0),
            Path("M8 7v7"),
            Path("M12 7v4"),
            Path("M16 7v9"),
        ],
        IconName::ShoppingBag => &[
            Path("M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4Z"),
            Path("M3 6h18"),
            Path("M16 10a4 4 0 0 1-8 0"),
        ],
        _ => return None,
    };
    Some(shapes)
}
