use std::sync::{Arc, Mutex};

use axum::routing::post;
use axum::{Json, Router};
use kilat_core::adapter::memory::MemoryCustomerRepository;
use kilat_core::domain::post::{ChangeRequest, PostChange, PostWords};
use kilat_core::domain::post_lesson::{PostExample, PostOpening};
use kilat_core::domain::post_port::{AdReasons, PostFacts, PostWriting, WriteRequest};
use kilat_insights::chat::{ChatApi, ChatConfig};
use kilat_insights::post_writer::PostWriter;
use serde_json::{json, Value};

type Calls = Arc<Mutex<Vec<Value>>>;

async fn build_writer(content: &'static str) -> (PostWriter, Calls) {
    let calls = Calls::default();
    let saved = calls.clone();
    let reply = move |Json(body): Json<Value>| async move {
        saved.lock().unwrap().push(body);
        Json(json!({ "choices": [{ "message": { "content": content } }] }))
    };
    let app = Router::new().route("/chat/completions", post(reply));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let chat = ChatApi::new(
        ChatConfig {
            base_url,
            api_key: "secret".into(),
            model: "test/model".into(),
        },
        Arc::new(MemoryCustomerRepository::default()),
    );
    (PostWriter::new(Arc::new(chat)), calls)
}

fn build_request() -> WriteRequest {
    WriteRequest {
        workspace_id: None,
        reasons: Some(AdReasons {
            start: "It starts with a problem".into(),
            offer: "It shows a date".into(),
            last_sentence: "It asks for one step".into(),
        }),
        facts: PostFacts {
            brand: "Northbeam".into(),
            sells: "Coffee beans".into(),
            product: "House Blend".into(),
            price: Some("14 USD".into()),
            product_text: "Whole beans".into(),
            words_of_the_owner: None,
            is_new: false,
            ..PostFacts::default()
        },
        buyers: String::new(),
        tone: String::new(),
        language: "German".into(),
        change: None,
        is_too_close: false,
        max_letters: None,
        theme: None,
        question: None,
        example: None,
        taken_lines: Vec::new(),
        left_out: vec!["billig".into()],
        found_words: Vec::new(),
    }
}

fn read_content(calls: &Calls) -> Value {
    let calls = calls.lock().unwrap();
    let messages = calls.last().unwrap()["messages"]
        .as_array()
        .unwrap()
        .clone();
    let content = messages.last().unwrap()["content"].as_str().unwrap();
    serde_json::from_str(content).unwrap()
}

#[tokio::test]
async fn send_facts_to_writer() {
    let reply = "{\"first_line\":\"Montag\",\"text\":\"Frisch.\",\"last_line\":\"Probier es\"}";
    let (writer, calls) = build_writer(reply).await;
    let words = writer.write_post(&build_request()).await.unwrap();
    assert_eq!(words.first_line, "Montag");
    let content = read_content(&calls);
    assert_eq!(content["language"], "German");
    assert_eq!(content["facts"]["price"], "14 USD");
    assert_eq!(content["task"], "");
}

#[tokio::test]
async fn send_change_to_writer() {
    let reply = "{\"first_line\":\"Neu\",\"text\":\"Frisch.\",\"last_line\":\"\"}";
    let (writer, calls) = build_writer(reply).await;
    let words = PostWords {
        first_line: "Alt".into(),
        ..PostWords::default()
    };
    let change = ChangeRequest {
        change: PostChange::Wish,
        wish: Some("Say hello".into()),
    };
    let request = WriteRequest {
        change: Some((change, words)),
        is_too_close: true,
        ..build_request()
    };
    writer.write_post(&request).await.unwrap();
    let content = read_content(&calls);
    let task = content["task"].as_str().unwrap();
    assert!(task.contains("\"wish\"") && task.contains("copied words"));
    assert_eq!(content["wish"], "Say hello");
    assert_eq!(content["words"]["first_line"], "Alt");
}

#[tokio::test]
async fn send_length_of_place() {
    let reply = "{\"first_line\":\"Neu\",\"text\":\"Frisch.\",\"last_line\":\"\"}";
    let (writer, calls) = build_writer(reply).await;
    let request = WriteRequest {
        max_letters: Some(280),
        ..build_request()
    };
    writer.write_post(&request).await.unwrap();
    let content = read_content(&calls);
    let task = content["task"].as_str().unwrap();
    assert!(task.contains("250 characters or fewer"), "{task}");
}

#[tokio::test]
async fn send_example_to_writer() {
    let reply = "{\"first_line\":\"Neu?\",\"text\":\"Frisch.\",\"last_line\":\"\"}";
    let (writer, calls) = build_writer(reply).await;
    let words = PostWords {
        first_line: "Alt?".into(),
        ..PostWords::default()
    };
    let request = WriteRequest {
        example: words.build_example(),
        ..build_request()
    };
    writer.write_post(&request).await.unwrap();
    let content = read_content(&calls);
    assert_eq!(content["example"]["first_line"], "Alt?");
    let task = content["task"].as_str().unwrap();
    assert!(task.contains("a new question"), "{task}");
    let change = ChangeRequest {
        change: PostChange::Shorter,
        wish: None,
    };
    let shorter = WriteRequest {
        change: Some((change, words)),
        ..request
    };
    writer.write_post(&shorter).await.unwrap();
    assert_eq!(read_content(&calls)["example"], Value::Null);
}

#[tokio::test]
async fn read_problems_of_sentences() {
    let reply = "{\"problems\":[{\"number\":2,\"true_sentence\":\"Ganze Bohnen.\"}]}";
    let (writer, calls) = build_writer(reply).await;
    let sentences = ["Montag.".to_string(), "Die besten Bohnen.".to_string()];
    let problems = writer.list_problems(&build_request(), &sentences).await;
    let problems = problems.unwrap();
    assert_eq!(problems[0].number, 2);
    let content = read_content(&calls);
    assert_eq!(content["sentences"][1]["text"], "Die besten Bohnen.");
}

#[tokio::test]
async fn send_opening_without_example() {
    let reply = "{\"first_line\":\"14 USD\",\"text\":\"Frisch.\",\"last_line\":\"\"}";
    let (writer, calls) = build_writer(reply).await;
    let request = WriteRequest {
        example: Some(PostExample::build_opening(PostOpening::Number)),
        ..build_request()
    };
    writer.write_post(&request).await.unwrap();
    let content = read_content(&calls);
    assert_eq!(content["example"], Value::Null);
    let task = content["task"].as_str().unwrap();
    assert!(task.contains("a number from the facts"), "{task}");
}

#[tokio::test]
async fn write_carousel_words() {
    let reply =
        "{\"cards\":[{\"large\":\"Montag\",\"small\":\"Frisch.\"},{\"large\":\"Dienstag\"}]}";
    let (writer, calls) = build_writer(reply).await;
    let words = PostWords {
        first_line: "Neu".into(),
        ..PostWords::default()
    };
    let cards = writer.write_cards(&build_request(), &words).await.unwrap();
    assert_eq!(
        (cards[0].large.as_str(), cards[0].small.as_str()),
        ("Montag", "Frisch.")
    );
    assert_eq!(
        (cards[1].large.as_str(), cards[1].small.as_str()),
        ("Dienstag", "")
    );
    let content = read_content(&calls);
    assert_eq!(content["words"]["first_line"], "Neu");
    assert_eq!(content["facts"]["product"], "House Blend");
}
