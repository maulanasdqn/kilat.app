#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use serde_json::{json, Value};
use uuid::Uuid;

use common::account_world::{AccountWorld, Answer};

const EMAIL: &str = "maya@example.com";

struct SharedCase {
    world: AccountWorld,
    cookie: String,
    folder: String,
    bookmark: String,
}

fn read_text(value: &Value) -> String {
    let text = value.as_str();
    text.expect("The answer has no text here.").to_string()
}

impl SharedCase {
    async fn build(is_share_open: bool) -> Self {
        let world = AccountWorld::build_with(is_share_open).await;
        let cookie = world.create_person_session(EMAIL).await;
        let draft = json!({ "kind": "ad", "target_id": world.ad.id, "title": "Beans" });
        let call = (Method::POST, "/bookmarks");
        let saved = world.send(call, Some(&cookie), draft).await.json;
        Self {
            folder: read_text(&saved["folder"]["id"]),
            bookmark: read_text(&saved["bookmark"]["id"]),
            world,
            cookie,
        }
    }

    async fn send_share(&self, method: Method) -> Answer {
        let path = format!("/folders/{}/share", self.folder);
        let cookie = Some(self.cookie.as_str());
        self.world.send((method, &path), cookie, Value::Null).await
    }

    async fn open_share(&self) -> String {
        self.world.accept_email_link(EMAIL, &self.cookie).await;
        let shared = self.send_share(Method::PUT).await;
        assert_eq!(shared.status, StatusCode::OK);
        read_text(&shared.json["share_token"])
    }

    async fn read_shared(&self, token: &str, visitor_id: Uuid) -> Answer {
        let path = format!("/shared/{token}?visitor_id={visitor_id}");
        self.world
            .send((Method::GET, &path), None, Value::Null)
            .await
    }

    async fn send_answer(&self, path: &str, body: Value) -> StatusCode {
        let path = format!("/shared/{path}");
        let answer = self.world.send((Method::POST, &path), None, body).await;
        answer.status
    }

    async fn list_answers(&self) -> Value {
        let path = format!("/folders/{}", self.folder);
        let call = (Method::GET, path.as_str());
        let page = self.world.send(call, Some(&self.cookie), Value::Null).await;
        page.json["answers"].clone()
    }
}

#[tokio::test]
async fn open_needs_confirmed_email() {
    let case = SharedCase::build(true).await;
    let refused = case.send_share(Method::PUT).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    let token = case.open_share().await;
    let again = case.send_share(Method::PUT).await;
    assert_eq!(read_text(&again.json["share_token"]), token);
}

#[tokio::test]
async fn read_shows_one_board() {
    let case = SharedCase::build(true).await;
    let token = case.open_share().await;
    let shared = case.read_shared(&token, Uuid::new_v4()).await;
    assert_eq!(shared.status, StatusCode::OK);
    assert_eq!(shared.json["name"], "My ideas");
    assert_eq!(shared.json["items"][0]["title"], "Fresh beans");
    let text = shared.json.to_string();
    assert!(!text.contains(EMAIL));
    assert!(!text.contains(&case.folder));
    case.send_share(Method::DELETE).await;
    let closed = case.read_shared(&token, Uuid::new_v4()).await;
    assert_eq!(closed.status, StatusCode::NOT_FOUND);
    let next = case.send_share(Method::PUT).await;
    assert_ne!(read_text(&next.json["share_token"]), token);
}

#[tokio::test]
async fn save_answers_without_account() {
    let case = SharedCase::build(true).await;
    let token = case.open_share().await;
    let visitor_id = Uuid::new_v4();
    let likes = format!("{token}/likes");
    let like = |is_liked: bool| json!({ "bookmark_id": case.bookmark, "visitor_id": visitor_id, "is_liked": is_liked });
    for _ in 0..2 {
        let status = case.send_answer(&likes, like(true)).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
    let comment = json!({
        "bookmark_id": case.bookmark, "visitor_id": visitor_id, "name": "Jo", "text": "Use this",
    });
    let comments = format!("{token}/comments");
    let status = case.send_answer(&comments, comment).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let answers = case.list_answers().await;
    assert_eq!(answers.as_array().map(Vec::len), Some(2));
    assert!(!answers.to_string().contains(&visitor_id.to_string()));
    let own = case.read_shared(&token, visitor_id).await.json;
    assert_eq!(own["items"][0]["is_liked"], true);
    assert!(!own.to_string().contains("Use this"));
    let other = case.read_shared(&token, Uuid::new_v4()).await.json;
    assert_eq!(other["items"][0]["is_liked"], false);
    case.send_answer(&likes, like(false)).await;
    assert_eq!(case.list_answers().await.as_array().map(Vec::len), Some(1));
}

#[tokio::test]
async fn reject_bad_answers() {
    let case = SharedCase::build(true).await;
    let token = case.open_share().await;
    let like =
        |id: String| json!({ "bookmark_id": id, "visitor_id": Uuid::new_v4(), "is_liked": true });
    let likes = format!("{token}/likes");
    let other = case
        .send_answer(&likes, like(Uuid::new_v4().to_string()))
        .await;
    assert_eq!(other, StatusCode::NOT_FOUND);
    let wrong = case
        .send_answer("wrong/likes", like(case.bookmark.clone()))
        .await;
    assert_eq!(wrong, StatusCode::NOT_FOUND);
    let mut last = StatusCode::NO_CONTENT;
    for _ in 0..60 {
        last = case.send_answer(&likes, like(case.bookmark.clone())).await;
    }
    assert_eq!(last, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn hide_boards_when_closed() {
    let case = SharedCase::build(false).await;
    case.world.accept_email_link(EMAIL, &case.cookie).await;
    let refused = case.send_share(Method::PUT).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    let shared = case.read_shared("any", Uuid::new_v4()).await;
    assert_eq!(shared.status, StatusCode::NOT_FOUND);
}
