use super::error::DomainError;
use super::job_status::JobStatus;

mod job_status_transitions {
    use super::*;

    #[test]
    fn accept_valid_transitions() {
        assert!(JobStatus::Pending.can_transition_to(JobStatus::Running));
        assert!(JobStatus::Running.can_transition_to(JobStatus::Completed));
        assert!(JobStatus::Running.can_transition_to(JobStatus::Failed));
        assert!(JobStatus::Failed.can_transition_to(JobStatus::Dead));
        assert!(JobStatus::Failed.can_transition_to(JobStatus::Pending));
        assert!(JobStatus::Dead.can_transition_to(JobStatus::Pending));
        assert!(JobStatus::Scheduled.can_transition_to(JobStatus::Pending));
        assert!(JobStatus::Running.can_transition_to(JobStatus::Pending));
    }

    #[test]
    fn reject_invalid_transitions() {
        assert!(!JobStatus::Pending.can_transition_to(JobStatus::Completed));
        assert!(!JobStatus::Completed.can_transition_to(JobStatus::Pending));
        assert!(!JobStatus::Pending.can_transition_to(JobStatus::Dead));
        assert!(!JobStatus::Completed.can_transition_to(JobStatus::Running));
        assert!(!JobStatus::Dead.can_transition_to(JobStatus::Failed));
        assert!(!JobStatus::Pending.can_transition_to(JobStatus::Failed));
    }

    #[test]
    fn is_terminal() {
        assert!(JobStatus::Completed.is_terminal());
        assert!(JobStatus::Dead.is_terminal());
        assert!(!JobStatus::Pending.is_terminal());
        assert!(!JobStatus::Scheduled.is_terminal());
        assert!(!JobStatus::Running.is_terminal());
        assert!(!JobStatus::Failed.is_terminal());
    }
}

mod scrape_job_request_serde {
    use super::super::entity::{ProfileStrategy, ProxyStrategy, ScrapeJobRequest, WorkflowStep};

    #[test]
    fn parse_minimal_json_defaults() {
        let json = r#"{"url": "https://example.com"}"#;
        let request: ScrapeJobRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.url, "https://example.com");
        assert_eq!(request.wait_ms, 3000);
        assert!(!request.screenshot);
        assert!(!request.include_html);
        assert!(!request.headful);
        assert_eq!(request.extract.len(), 0);
        assert!(request.script.is_none());
        assert_eq!(request.workflow.len(), 0);
        assert!(request.geo.is_none());
        assert!(matches!(request.proxy_strategy, ProxyStrategy::Auto));
        assert!(matches!(request.profile_strategy, ProfileStrategy::Auto));
    }

    #[test]
    fn encode_and_parse_json() {
        let json = r#"{
            "url": "https://example.com",
            "extract": [".title", ".body"],
            "script": "return document.title",
            "workflow": [
                {"type": "click", "selector": ".btn"},
                {"type": "delay", "duration_ms": 500}
            ],
            "screenshot": true,
            "include_html": true,
            "wait_ms": 5000,
            "headful": true,
            "geo": "US",
            "proxy_strategy": {"type": "carrier", "name": "tmobile"},
            "profile_strategy": {"type": "named", "name": "win11_rtx"}
        }"#;
        let request: ScrapeJobRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.url, "https://example.com");
        assert_eq!(request.extract, vec![".title", ".body"]);
        assert_eq!(request.script.as_deref(), Some("return document.title"));
        assert_eq!(request.workflow.len(), 2);
        assert!(request.screenshot);
        assert!(request.include_html);
        assert_eq!(request.wait_ms, 5000);
        assert!(request.headful);
        assert_eq!(request.geo.as_deref(), Some("US"));
        assert!(
            matches!(request.proxy_strategy, ProxyStrategy::Carrier { ref name } if name == "tmobile")
        );
        assert!(
            matches!(request.profile_strategy, ProfileStrategy::Named { ref name } if name == "win11_rtx")
        );

        let serialized = serde_json::to_value(&request).unwrap();
        let deserialized: ScrapeJobRequest = serde_json::from_value(serialized).unwrap();
        assert_eq!(deserialized.url, request.url);
        assert_eq!(deserialized.wait_ms, request.wait_ms);
    }

    #[test]
    fn parse_proxy_strategy_variants() {
        let auto: ProxyStrategy = serde_json::from_str(r#"{"type":"auto"}"#).unwrap();
        assert!(matches!(auto, ProxyStrategy::Auto));

        let carrier: ProxyStrategy =
            serde_json::from_str(r#"{"type":"carrier","name":"tmobile"}"#).unwrap();
        assert!(matches!(carrier, ProxyStrategy::Carrier { ref name } if name == "tmobile"));

        let none: ProxyStrategy = serde_json::from_str(r#"{"type":"none"}"#).unwrap();
        assert!(matches!(none, ProxyStrategy::None));
    }

    #[test]
    fn parse_profile_strategy_variants() {
        let auto: ProfileStrategy = serde_json::from_str(r#"{"type":"auto"}"#).unwrap();
        assert!(matches!(auto, ProfileStrategy::Auto));

        let named: ProfileStrategy =
            serde_json::from_str(r#"{"type":"named","name":"chrome_mac"}"#).unwrap();
        assert!(matches!(named, ProfileStrategy::Named { ref name } if name == "chrome_mac"));

        let random: ProfileStrategy = serde_json::from_str(r#"{"type":"random"}"#).unwrap();
        assert!(matches!(random, ProfileStrategy::Random));
    }

    #[test]
    fn parse_workflow_step_variants() {
        let click: WorkflowStep =
            serde_json::from_str(r#"{"type":"click","selector":".btn"}"#).unwrap();
        assert!(matches!(click, WorkflowStep::Click { ref selector } if selector == ".btn"));

        let delay: WorkflowStep =
            serde_json::from_str(r#"{"type":"delay","duration_ms":1000}"#).unwrap();
        assert!(matches!(delay, WorkflowStep::Delay { duration_ms: 1000 }));

        let extract: WorkflowStep = serde_json::from_str(
            r#"{"type":"extract","name":"items","selector":".item","limit":50}"#,
        )
        .unwrap();
        assert!(
            matches!(extract, WorkflowStep::Extract { ref name, ref selector, limit } if name == "items" && selector == ".item" && limit == Some(50))
        );

        let script: WorkflowStep =
            serde_json::from_str(r#"{"type":"script","code":"return 1"}"#).unwrap();
        assert!(matches!(script, WorkflowStep::Script { ref code, .. } if code == "return 1"));
    }
}

mod domain_error_display {
    use super::*;

    #[test]
    fn format_error_messages() {
        assert_eq!(
            DomainError::NotFound("user".into()).to_string(),
            "not found: user"
        );
        assert_eq!(
            DomainError::AlreadyExists("email".into()).to_string(),
            "already exists: email"
        );
        assert_eq!(DomainError::Unauthorized.to_string(), "unauthorized");
        assert_eq!(
            DomainError::RateLimitExceeded.to_string(),
            "rate limit exceeded"
        );
        assert_eq!(
            DomainError::ConcurrencyLimitExceeded.to_string(),
            "concurrency limit exceeded"
        );
        assert_eq!(DomainError::TenantInactive.to_string(), "tenant inactive");
        assert_eq!(
            DomainError::InvalidInput("bad url".into()).to_string(),
            "invalid input: bad url"
        );
        assert_eq!(
            DomainError::ScrapeBlocked.to_string(),
            "scrape blocked by target site"
        );
        assert_eq!(
            DomainError::Upstream("timeout".into()).to_string(),
            "upstream error: timeout"
        );
    }
}
