use super::*;

#[test]
fn find_page_and_post() {
    let id = "a1".to_string();
    let planned = find_help_page(&Route::Planned { id: id.clone() });
    assert_eq!(planned, "/publish/a1/planned");
    assert_eq!(find_post_id(&planned), Some(id));
    let help = Route::Help {
        from: planned.clone(),
    };
    assert_eq!(find_help_page(&help), planned);
    assert_eq!(find_help_page(&Route::Dashboard {}), "/");
    assert_eq!(find_post_id("/settings"), None);
    assert_eq!(find_post_id(""), None);
}

#[test]
fn restore_page_from_address() {
    let help = Route::Help {
        from: "/create/posts/a1".to_string(),
    };
    assert_eq!(help.to_string().parse::<Route>().ok(), Some(help));
}

#[test]
fn build_request_of_post() {
    let request = HelpRequest::build("It stopped".to_string(), "/create/posts/a1");
    assert_eq!(request.post_id.as_deref(), Some("a1"));
    assert_eq!(request.page.as_deref(), Some("/create/posts/a1"));
    let plain = HelpRequest::build("It stopped".to_string(), "");
    assert_eq!((plain.post_id, plain.page), (None, None));
}

#[test]
fn open_correct_pages() {
    let list_links = |from: &str, late: &[&str]| {
        let late: Vec<String> = late.iter().map(ToString::to_string).collect();
        let answers = list_quick_answers(from, &late, true).into_iter();
        let links = answers.map(|answer| answer.link.1.to_string());
        links.collect::<Vec<String>>()
    };
    let plain = ["/publish", "/create", "/settings/credits"];
    assert_eq!(list_links("/", &[]), plain);
    assert_eq!(list_links("/", &["a2"])[0], "/publish/a2");
    assert_eq!(list_links("/", &["a2", "a3"])[0], "/publish/late/each");
    assert_eq!(list_links("/publish/a1", &[])[1], "/create/posts/a1");
}

#[test]
fn write_three_steps_only() {
    let answers = list_quick_answers("", &[], true);
    assert!(answers.iter().all(|answer| answer.steps.len() <= 3));
    assert_eq!(list_quick_answers("", &[], false).len(), 2);
}
