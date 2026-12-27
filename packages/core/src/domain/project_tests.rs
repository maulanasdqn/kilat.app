use chrono::Utc;

use super::*;

fn build_draft(template: ProjectTemplate) -> ProjectDraft {
    ProjectDraft {
        name: " Sales ".to_string(),
        short_name: "sal".to_string(),
        template,
    }
}

fn list_names(project: &Project) -> Vec<&str> {
    let names = project.statuses.iter().map(|status| status.name.as_str());
    names.collect()
}

#[test]
fn build_sales_project() {
    let draft = build_draft(ProjectTemplate::Sales);
    let project = draft.build_project("USD", Utc::now()).unwrap();
    let names = [
        "Candidate",
        "Emailed",
        "Replied",
        "Negotiate",
        "Win",
        "Lose",
    ];
    assert_eq!(list_names(&project), names);
    assert_eq!(project.name, "Sales");
    assert_eq!(project.short_name, "SAL");
    assert_eq!(project.statuses[4].status_type, StatusType::Done);
    assert_eq!(project.statuses[5].status_type, StatusType::Closed);
    assert!(project.statuses.iter().all(|status| status.is_fixed));
}

#[test]
fn build_development_project() {
    let draft = build_draft(ProjectTemplate::Development);
    let project = draft.build_project("USD", Utc::now()).unwrap();
    let names = ["Backlog", "Todo", "In Progress", "Review", "Done"];
    assert_eq!(list_names(&project), names);
}

#[test]
fn reject_wrong_short_name() {
    for text in ["S", "TOOLONG", "S A", "sal-", "é1"] {
        let draft = ProjectDraft {
            short_name: text.to_string(),
            ..build_draft(ProjectTemplate::Sales)
        };
        assert!(draft.build_project("USD", Utc::now()).is_err(), "{text}");
    }
}

#[test]
fn find_currency_of_country() {
    let find = |code: &str| find_currency(&[code.to_string()]);
    assert_eq!(find("DE"), "EUR");
    assert_eq!(find("GB"), "GBP");
    assert_eq!(find("US"), "USD");
    assert_eq!(find_currency(&[]), "USD");
}
