use kilat_core::domain::entity::WorkflowStep;
use kilat_sources::collect::{build_job_request, CollectRequest, CollectSource};

fn build_request(source: CollectSource, query: &str) -> CollectRequest {
    CollectRequest {
        source,
        query: query.to_string(),
        country: Some("AU".to_string()),
        is_name: false,
        is_full: false,
    }
}

#[test]
fn build_long_page_script() {
    let request = build_request(CollectSource::MetaPage, "75393241556");
    let job = build_job_request(&request).expect("a page id must make a job");
    assert!(job.script.is_none());
    assert!(job.url.contains("view_all_page_id=75393241556"));
    let [WorkflowStep::Script {
        name,
        code,
        timeout_seconds,
    }] = job.workflow.as_slice()
    else {
        panic!(
            "The page job must have one script step, not {:?}.",
            job.workflow
        );
    };
    assert_eq!(name, "script");
    assert_eq!(*timeout_seconds, Some(65));
    assert!(code.contains("const SCROLL_MS = 55000;"));
}

#[test]
fn build_facebook_page_job() {
    let request = build_request(CollectSource::FacebookPage, "drinkolipop");
    let job = build_job_request(&request).expect("a handle must make a job");
    assert_eq!(job.url, "https://www.facebook.com/drinkolipop");
    assert!(job.script.is_some());
    assert!(job.workflow.is_empty());
}
