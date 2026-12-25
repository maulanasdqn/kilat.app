use super::*;

#[test]
fn offer_other_address() {
    let build = |address: &str| build_home_error(BlogProblem::Refused, address).to_string();
    let plain = build("www.northbeam.example");
    assert!(plain.contains("We found no WordPress at www.northbeam.example."));
    assert!(plain.contains("such as blog.northbeam.example?"));
    for address in ["blog.northbeam.example", "northbeam.example/news"] {
        assert!(!build(address).contains("such as"));
    }
    let silent = build_home_error(BlogProblem::Silent, "northbeam.example");
    assert!(silent.to_string().contains("does not answer"));
}

#[test]
fn show_login_problem() {
    let build = |problem| build_login_error(problem, "northbeam.example").to_string();
    assert!(build(BlogProblem::Rights).contains("cannot publish on northbeam.example"));
    assert!(build(BlogProblem::Login).contains("did not accept this login"));
    assert!(build(BlogProblem::Silent).contains("does not answer"));
}
