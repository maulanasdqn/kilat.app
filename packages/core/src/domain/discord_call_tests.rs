use serde_json::json;

use super::*;

fn build_call() -> Value {
    json!({
        "type": 2, "guild_id": "11", "channel_id": "22",
        "guild": { "id": "11", "name": "Coffee Makers Club" },
        "channel": { "id": "22", "name": "where-to-buy" },
        "member": { "user": { "id": "44", "username": "seller" } },
        "data": {
            "type": 3, "name": "Add to kilat", "target_id": "33",
            "resolved": { "messages": { "33": {
                "id": "33", "channel_id": "22", "timestamp": "2027-01-01T10:00:00.000000+00:00",
                "content": " <@55> who sends fresh beans to Texas? ",
                "author": { "id": "66", "username": "maya.brews", "avatar": "abc" }
            } } }
        }
    })
}

fn read_picked(call: &Value) -> PickedMessage {
    match read_discord_call(call) {
        DiscordCall::Message(message) => *message,
        other => panic!("The call has no message: {other:?}"),
    }
}

#[test]
fn read_message_with_places() {
    let message = read_picked(&build_call());
    assert_eq!(message.user_id, "44");
    let draft = &message.draft;
    assert_eq!(draft.text, "@person who sends fresh beans to Texas?");
    assert_eq!(draft.link, "https://discord.com/channels/11/22/33");
    assert_eq!(draft.server.as_deref(), Some("Coffee Makers Club"));
    assert_eq!(draft.channel.as_deref(), Some("where-to-buy"));
    let all = format!("{message:?}");
    let has_writer = ["66", "maya.brews", "abc", "55"];
    assert!(!has_writer.iter().any(|part| all.contains(part)));
}

#[test]
fn read_message_without_names() {
    let mut call = build_call();
    call["guild"] = json!({ "id": "11", "locale": "en-US" });
    call["channel"] = Value::Null;
    let draft = read_picked(&call).draft;
    assert_eq!((draft.server, draft.channel), (None, None));
}

#[test]
fn read_other_calls() {
    assert_eq!(read_discord_call(&json!({ "type": 1 })), DiscordCall::Ping);
    assert_eq!(read_discord_call(&json!({})), DiscordCall::Other);
    let mut private = build_call();
    private["guild_id"] = Value::Null;
    assert_eq!(read_discord_call(&private), DiscordCall::Private);
    let mut bad = build_call();
    bad["guild_id"] = json!("11/../..");
    assert_eq!(read_discord_call(&bad), DiscordCall::Other);
}

#[test]
fn hide_ids_in_text() {
    let text = "Hi <@!1>, ask <@&2> in <#3> <:bean:4> <a:cup:5> if 2 < 3 > 1 <b> é<";
    let shown = "Hi @person, ask @role in #channel :bean: :cup: if 2 < 3 > 1 <b> é<";
    assert_eq!(hide_marks(text), shown);
}
