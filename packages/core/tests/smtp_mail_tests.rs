use kilat_core::adapter::smtp_mail::SmtpMailer;
use kilat_core::domain::mail_port::{Mail, Mailer};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

const SENDER: &str = "kilat <hello@kilat.example>";
const STOP_LINK: &str =
    "https://kilat.example/api/v1/mails/stop?kind=daily&key=a1b2c3d4e5f6g7h8i9j0a1b2c3d4e5f6g7h8";

fn build_mail(to: &str) -> Mail {
    Mail {
        to: to.into(),
        subject: "Confirm your email".into(),
        text: "Open this link.".into(),
        html: Some("<p>Open this page.</p>".into()),
        stop_link: Some(STOP_LINK.into()),
        reply_to: Some("mia@shop.example".into()),
    }
}

fn find_reply(line: &str) -> Option<&'static str> {
    match line.split_whitespace().next().unwrap_or_default() {
        "DATA" => Some("354 Go\r\n"),
        "EHLO" | "MAIL" | "RCPT" | "." | "QUIT" => Some("250 OK\r\n"),
        _ => None,
    }
}

async fn start_server() -> (String, JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("The test found no port. Check the test setup.");
    let address = listener
        .local_addr()
        .expect("The test found no address. Check the test setup.");
    let reader = tokio::spawn(async move {
        let (stream, _) = listener
            .accept()
            .await
            .expect("The test found no client. Check the test setup.");
        let (input, mut output) = stream.into_split();
        output
            .write_all(b"220 test\r\n")
            .await
            .expect("The test found no hello. Check the test setup.");
        let mut lines = BufReader::new(input).lines();
        let mut seen = String::new();
        while let Ok(Some(line)) = lines.next_line().await {
            if let Some(reply) = find_reply(&line) {
                output
                    .write_all(reply.as_bytes())
                    .await
                    .expect("The test found no reply. Check the test setup.");
            }
            seen.push_str(&line);
            seen.push('\n');
            if line == "." {
                break;
            }
        }
        seen
    });
    (format!("smtp://{address}"), reader)
}

#[tokio::test]
async fn send_mail_to_server() {
    let (url, server) = start_server().await;
    let mailer = SmtpMailer::build(&url, SENDER).expect("The mailer did not build.");
    let sent = mailer.send_mail(&build_mail("ana@shop.example")).await;
    sent.expect("The email did not go out.");
    let seen = server.await.expect("The server stopped.");
    assert!(seen.contains("RCPT TO:<ana@shop.example>"));
    assert!(seen.contains("Reply-To: mia@shop.example"));
    assert!(seen.contains("From: kilat <hello@kilat.example>"));
    assert!(seen.contains("Subject: Confirm your email"));
    assert!(seen.contains("multipart/alternative"));
    assert!(seen.contains("Open this link."));
    assert!(seen.contains("<p>Open this page.</p>"));
    assert!(seen.contains(&format!("List-Unsubscribe: <{STOP_LINK}>")));
    assert!(seen.contains("List-Unsubscribe-Post: List-Unsubscribe=One-Click"));
}

#[tokio::test]
async fn reject_header_in_receiver() {
    let mailer = SmtpMailer::build("smtp://127.0.0.1:9", SENDER)
        .expect("The test found no mailer. Check the test setup.");
    let to = "ana@shop.example\r\nBcc: other@shop.example";
    let sent = mailer.send_mail(&build_mail(to)).await;
    assert!(sent.is_err_and(|err| err.to_string().contains("not an email")));
}

#[test]
fn hide_password_in_error() {
    let built = SmtpMailer::build("mail://user:secret-word@host", SENDER);
    let message = built.err().map(|err| err.to_string()).unwrap_or_default();
    assert!(message.contains("SMTP_URL"));
    assert!(!message.contains("secret-word"));
}
