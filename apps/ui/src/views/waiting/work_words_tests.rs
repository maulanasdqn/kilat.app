use super::*;

fn build_card(template: ProjectTemplate) -> WorkCard {
    WorkCard {
        id: "c1".to_string(),
        project_id: "p1".to_string(),
        number: 4,
        title: "Harbor View Inn".to_string(),
        detail: "You emailed them 6 days ago".to_string(),
        days_late: 2,
        template,
        status_id: "s1".to_string(),
        done_status_id: None,
    }
}

fn build_news(kind: NewsKind, minutes_ago: i64) -> WorkNews {
    WorkNews {
        kind,
        project_id: "p1".to_string(),
        card_id: "c1".to_string(),
        number: 4,
        title: "Fern Hotel".to_string(),
        text: String::new(),
        from: Some("mia@example.com".to_string()),
        created_at: "2026-12-20T10:00:00Z".to_string(),
        minutes_ago,
    }
}

#[test]
fn format_work_of_today() {
    let sales = build_card(ProjectTemplate::Sales);
    let issue = build_card(ProjectTemplate::Development);
    assert_eq!(
        get_due_title(std::slice::from_ref(&sales)),
        "Follow up today"
    );
    assert_eq!(get_due_title(&[sales, issue]), "Due today");
    assert_eq!(format_late(0), None);
    assert_eq!(format_late(1).as_deref(), Some("1 day late"));
    assert_eq!(format_late(2).as_deref(), Some("2 days late"));
}

#[test]
fn format_news_of_team() {
    let line = |minutes| format_news_line(&build_news(NewsKind::Given, minutes));
    assert_eq!(line(0), "mia@example.com, just now");
    assert_eq!(line(1), "mia@example.com, 1 minute ago");
    assert_eq!(line(119), "mia@example.com, 1 hour ago");
    let given = format_news_title(&build_news(NewsKind::Given, 1));
    assert_eq!(given, "Fern Hotel is yours now");
    let note = format_news_title(&build_news(NewsKind::Note, 1));
    assert_eq!(note, "A note on Fern Hotel");
    let news = WorkNews {
        from: None,
        ..build_news(NewsKind::Note, 5)
    };
    assert_eq!(format_news_line(&news), "Your team, 5 minutes ago");
}
