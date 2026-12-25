use super::*;

async fn send(address: &str, has_local: bool) -> Option<BlogProblem> {
    let url = Url::parse(address).expect("The address is correct.");
    let call = WebCall::new(Method::GET, url);
    OpenWeb { has_local }.send(call).await.err()
}

#[tokio::test]
async fn reject_closed_addresses() {
    for address in [
        "http://northbeam.example/",
        "https://me:secret@northbeam.example/",
        "https://northbeam.example:8443/",
        "ftp://northbeam.example/",
    ] {
        let problem = send(address, false).await;
        assert_eq!(problem, Some(BlogProblem::Refused), "{address}");
    }
}

#[tokio::test]
async fn reject_private_hosts() {
    for address in [
        "https://localhost/",
        "https://127.0.0.1/",
        "https://[::1]/",
        "https://169.254.169.254/latest",
        "https://10.0.0.7/",
        "https://0x7f000001/",
    ] {
        let problem = send(address, false).await;
        assert_eq!(problem, Some(BlogProblem::Silent), "{address}");
    }
}
