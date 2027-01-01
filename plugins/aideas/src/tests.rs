use plugins::testing::Client;
use serde_json::json;

use super::*;

const ENDPOINT: &str = ENDPOINT_GO;

fn response(reply: &str, furni: &[(&str, i32, i32, i32)]) -> String {
    let pieces: Vec<serde_json::Value> = furni
        .iter()
        .map(|(code, x, y, rotation)| json!({"code": code, "x": x, "y": y, "rotation": rotation}))
        .collect();
    let content = json!({"reply": reply, "furni": pieces}).to_string();
    json!({"choices": [{"message": {"content": content}}]}).to_string()
}

fn reply_only(reply: &str) -> String {
    let content = json!({"reply": reply}).to_string();
    json!({"choices": [{"message": {"content": content}}]}).to_string()
}

fn lookup(item: &str) -> String {
    let content = json!({"lookup": item}).to_string();
    json!({"choices": [{"message": {"content": content}}]}).to_string()
}

fn room_with_furniture() -> Client<Aideas> {
    let mut client = Client::with(Aideas { api_key: "test-key".to_owned(), ..Default::default() });
    client.change_room(|room| {
        room.width = 6;
        room.length = 6;
    });
    client.room_has("sofa_blue");
    client.has_furni("plant");
    client
}

#[test]
fn the_window_opens_and_asks_for_a_key() {
    let mut client = Client::with(Aideas::default());
    client.command("aideas");
    let mut window = client.open(Aideas::PANEL);
    assert!(window.shows("OpenCode API key"));
    assert!(window.shows("Paste your OpenCode API key"));
}

#[test]
fn it_asks_for_the_key_before_spending_anything() {
    let mut client = Client::with(Aideas::default());
    client.room_has("sofa_blue");
    let mut window = client.open(Aideas::PANEL);
    assert!(window.shows("Paste your OpenCode API key"));
    assert!(client.done().iter().all(|call| !call.starts_with("Web.request")));
}

#[test]
fn a_plan_is_shown_with_blueprints_and_copied_as_a_preset() {
    let mut client = room_with_furniture();
    let mut window = client.open(Aideas::PANEL);
    window.write("Describe the room you want", "A cosy corner");
    window.click("Send");
    assert!(client.plugin().asking);
    client.page_replies_json(
        ENDPOINT,
        200,
        &response("A cosy corner", &[("sofa_blue", 2, 3, 4), ("plant", 0, 0, 2), ("ghost_chair", 1, 1, 0), ("plant", 9, 9, 0)]),
    );
    assert!(!client.plugin().asking);
    assert_eq!(client.plugin().answer, "A cosy corner");
    assert_eq!(client.plugin().pieces.len(), 2);
    assert_eq!(client.plugin().dropped, 2);
    assert!(client.plugin().ghosts);
    assert!(client.open(Aideas::PANEL).shows("A cosy corner"));
    client.open(Aideas::PANEL).click("Copy preset");
    assert!(client.did(|| Clipboard.write(
        r#"{"furni":[{"id":1,"className":"sofa_blue","location":{"x":2,"y":3,"z":0},"rotation":4},{"id":2,"className":"plant","location":{"x":0,"y":0,"z":0},"rotation":2}],"wired":{}}"#
    )));
}

#[test]
fn models_are_listed_from_the_api_key_and_can_be_refreshed() {
    let mut client = Client::with(Aideas { api_key: "test-key".to_owned(), ..Default::default() });
    {
        let mut window = client.open(Aideas::PANEL);
        window.click("Settings");
        window.click("Refresh models");
    }
    client.page_replies_json(MODELS_GO, 200, r#"{"data":[{"id":"model-b"},{"id":"model-a"},{"id":"model-b"}]}"#);
    assert_eq!(client.plugin().models, vec!["model-a", "model-b"]);
    {
        let mut window = client.open(Aideas::PANEL);
        window.click("Refresh models");
    }
    client.page_replies_json(MODELS_GO, 200, r#"{"data":[{"id":"model-c"}]}"#);
    assert_eq!(client.plugin().models, vec!["model-c"]);
}

#[test]
fn a_refused_request_shows_what_the_page_said() {
    let mut client = room_with_furniture();
    let mut window = client.open(Aideas::PANEL);
    window.write("Describe the room you want", "A cosy corner");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 402, r#"{"error":{"message":"Your balance is empty"}}"#);
    assert_eq!(client.plugin().error, "Your balance is empty");
    assert!(!client.plugin().asking);
    assert!(client.plugin().turns.is_empty());
}

#[test]
fn blueprints_are_only_shown_while_the_switch_is_on() {
    let mut client = Client::with(Aideas {
        api_key: "test-key".to_owned(),
        show_ghosts: false,
        ..Default::default()
    });
    client.change_room(|room| {
        room.width = 6;
        room.length = 6;
    });
    client.room_has("sofa_blue");
    let mut window = client.open(Aideas::PANEL);
    window.write("Describe the room you want", "A cosy corner");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &response("Here it is", &[("sofa_blue", 2, 3, 4)]));
    assert!(!client.plugin().ghosts);
    client.open(Aideas::PANEL).toggle("Show as blueprints");
    assert!(client.plugin().ghosts);
    client.open(Aideas::PANEL).toggle("Show as blueprints");
    assert!(!client.plugin().ghosts);
}

#[test]
fn the_chat_follows_the_conversation_until_it_is_cleared() {
    let mut client = room_with_furniture();
    let mut window = client.open(Aideas::PANEL);
    window.write("Describe the room you want", "A cosy corner");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &response("First plan", &[("sofa_blue", 2, 3, 4)]));
    assert_eq!(client.plugin().turns.len(), 1);
    assert_eq!(client.plugin().history.len(), 2);
    assert!(client.plugin().prompt.is_empty());
    let mut window = client.open(Aideas::PANEL);
    window.write("Describe the room you want", "Move the sofa to the corner");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &response("Moved it", &[("sofa_blue", 0, 0, 2)]));
    assert_eq!(client.plugin().turns.len(), 2);
    assert_eq!(client.plugin().history.len(), 4);
    assert_eq!(client.plugin().answer, "Moved it");
    assert_eq!(client.plugin().pieces[0].x, 0);
    assert!(client.open(Aideas::PANEL).shows("Move the sofa to the corner"));
    client.open(Aideas::PANEL).click("New chat");
    assert!(client.plugin().turns.is_empty());
    assert!(client.plugin().history.is_empty());
    assert!(client.plugin().pieces.is_empty());
    assert!(!client.plugin().ghosts);
}

#[test]
fn the_conversation_is_trimmed_and_keeps_the_latest_turns() {
    let mut client = room_with_furniture();
    for round in 0..8 {
        let words = format!("Round {round}");
        let mut window = client.open(Aideas::PANEL);
        window.write("Describe the room you want", &words);
        window.click("Send");
        client.page_replies_json(ENDPOINT, 200, &response(&format!("Answer {round}"), &[("sofa_blue", 1, 1, 0)]));
    }
    assert_eq!(client.plugin().turns.len(), MOST_TURNS);
    assert_eq!(client.plugin().history.len(), MOST_TURNS * 2);
    assert_eq!(client.plugin().turns[0].ask, "Round 2");
}

#[test]
fn a_question_keeps_the_plan_and_only_answers() {
    let mut client = room_with_furniture();
    let mut window = client.open(Aideas::PANEL);
    window.write("Describe the room you want", "A cosy corner");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &response("First plan", &[("sofa_blue", 2, 3, 4)]));
    let mut window = client.open(Aideas::PANEL);
    window.write("Describe the room you want", "What is that sofa?");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &reply_only("It is a blue sofa"));
    assert_eq!(client.plugin().pieces.len(), 1);
    assert_eq!(client.plugin().answer, "It is a blue sofa");
    assert!(client.plugin().ghosts);
}

#[test]
fn a_market_question_asks_the_hotel_before_answering() {
    let mut client = room_with_furniture();
    let mut window = client.open(Aideas::PANEL);
    window.write("Describe the room you want", "How much is that sofa worth?");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &lookup("sofa_blue"));
    assert!(client.plugin().asking);
    assert_eq!(client.plugin().waiting.as_deref(), Some("sofa_blue"));
    client.happens(MarketPrices {
        name: "Blue sofa".to_owned(),
        class: "sofa_blue".to_owned(),
        average: 120,
        lowest: 99,
        offers: 3,
        days: Vec::new(),
    });
    client.page_replies_json(ENDPOINT, 200, &reply_only("Around 120 credits, 3 for sale"));
    assert!(!client.plugin().asking);
    assert_eq!(client.plugin().answer, "Around 120 credits, 3 for sale");
    assert_eq!(client.plugin().turns.len(), 1);
}
