use super::*;

#[test]
fn build_route_of_opening() {
    assert_eq!(build_start_route(None).to_string(), "/create");
    for name in ["question", "number", "plain"] {
        let route = build_start_route(PostOpening::find(name));
        assert_eq!(route.to_string(), format!("/create/start/{name}"));
    }
    assert_eq!(PostOpening::find("joke"), None);
    let line = format_opening_line(PostOpening::Number);
    assert_eq!(line, "This post starts with a number");
}
