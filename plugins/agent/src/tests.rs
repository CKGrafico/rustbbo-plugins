use plugins::testing::Client;
use serde_json::json;

use super::*;

const ENDPOINT: &str = "https://opencode.ai/inference/go/openai/v1/chat/completions";
const MODELS: &str = "https://opencode.ai/inference/go/openai/v1/models";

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

fn room_with_furniture() -> Client<Agent> {
    let mut client = Client::with(Agent { api_key: "test-key".to_owned(), ..Default::default() });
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
    let mut client = Client::with(Agent::default());
    client.command("agent");
    let mut window = client.open(Agent::PANEL);
    assert!(window.shows("API key"));
    assert!(window.shows("Paste your API key"));
}

#[test]
fn it_asks_for_the_key_before_spending_anything() {
    let mut client = Client::with(Agent::default());
    client.room_has("sofa_blue");
    let mut window = client.open(Agent::PANEL);
    assert!(window.shows("Paste your API key"));
    assert!(client.done().iter().all(|call| !call.starts_with("Web.request")));
}

#[test]
fn a_plan_is_shown_with_blueprints_and_copied_as_a_preset() {
    let mut client = room_with_furniture();
    let mut window = client.open(Agent::PANEL);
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
    assert!(client.open(Agent::PANEL).shows("A cosy corner"));
    client.open(Agent::PANEL).click("Copy preset");
    assert!(client.did(|| Clipboard.write(
        r#"{"furni":[{"id":1,"className":"sofa_blue","location":{"x":2,"y":3,"z":0},"rotation":4},{"id":2,"className":"plant","location":{"x":0,"y":0,"z":0},"rotation":2}],"wired":{}}"#
    )));
}

#[test]
fn models_are_listed_from_the_api_key_and_can_be_refreshed() {
    let mut client = Client::with(Agent { api_key: "test-key".to_owned(), ..Default::default() });
    {
        client.open(Agent::PANEL).click("Settings");
        let mut window = client.open(Agent::OPTIONS_WINDOW);
        window.click("Refresh models");
    }
    client.page_replies_json(MODELS, 200, r#"{"data":[{"id":"model-b"},{"id":"model-a"},{"id":"model-b"}]}"#);
    assert_eq!(client.plugin().models, vec!["model-a", "model-b"]);
    {
        let mut window = client.open(Agent::OPTIONS_WINDOW);
        window.click("Refresh models");
    }
    client.page_replies_json(MODELS, 200, r#"{"data":[{"id":"model-c"}]}"#);
    assert_eq!(client.plugin().models, vec!["model-c"]);
}

#[test]
fn a_refused_request_shows_what_the_page_said() {
    let mut client = room_with_furniture();
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "A cosy corner");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 402, r#"{"error":{"message":"Your balance is empty"}}"#);
    assert_eq!(client.plugin().error, "Your balance is empty");
    assert!(!client.plugin().asking);
    assert!(client.plugin().turns.is_empty());
}

#[test]
fn blueprints_are_only_shown_while_the_switch_is_on() {
    let mut client = Client::with(Agent {
        api_key: "test-key".to_owned(),
        show_ghosts: false,
        ..Default::default()
    });
    client.change_room(|room| {
        room.width = 6;
        room.length = 6;
    });
    client.room_has("sofa_blue");
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "A cosy corner");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &response("Here it is", &[("sofa_blue", 2, 3, 4)]));
    assert!(!client.plugin().ghosts);
    client.open(Agent::PANEL).toggle("Show as blueprints");
    assert!(client.plugin().ghosts);
    client.open(Agent::PANEL).toggle("Show as blueprints");
    assert!(!client.plugin().ghosts);
}

#[test]
fn the_chat_follows_the_conversation_until_it_is_cleared() {
    let mut client = room_with_furniture();
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "A cosy corner");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &response("First plan", &[("sofa_blue", 2, 3, 4)]));
    assert_eq!(client.plugin().turns.len(), 1);
    assert_eq!(client.plugin().history.len(), 2);
    assert!(client.plugin().prompt.is_empty());
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "Move the sofa to the corner");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &response("Moved it", &[("sofa_blue", 0, 0, 2)]));
    assert_eq!(client.plugin().turns.len(), 2);
    assert_eq!(client.plugin().history.len(), 4);
    assert_eq!(client.plugin().answer, "Moved it");
    assert_eq!(client.plugin().pieces[0].x, 0);
    assert!(client.open(Agent::PANEL).shows("Move the sofa to the corner"));
    client.open(Agent::PANEL).click("New chat");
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
        let mut window = client.open(Agent::PANEL);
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
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "A cosy corner");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &response("First plan", &[("sofa_blue", 2, 3, 4)]));
    let mut window = client.open(Agent::PANEL);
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
    let mut window = client.open(Agent::PANEL);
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

fn content_response(content: serde_json::Value) -> String {
    json!({"choices": [{"message": {"content": content.to_string()}}]}).to_string()
}

#[test]
fn wired_plans_are_exported_and_kept_between_edits() {
    let mut client = Client::with(Agent { api_key: "test-key".to_owned(), ..Default::default() });
    client.change_room(|room| {
        room.width = 6;
        room.length = 6;
    });
    client.room_has("lamp_1");
    client.has_furni("wf_trg_click_furni");
    client.has_furni("wf_act_toggle_state");
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "Make a button");
    window.click("Send");
    let plan = json!({"reply": "Press it", "furni": [
        {"key": "btn", "code": "wf_trg_click_furni", "x": 0, "y": 5},
        {"key": "tog", "code": "wf_act_toggle_state", "x": 0, "y": 5, "z": 0.01},
        {"key": "lamp", "code": "lamp_1", "x": 2, "y": 2}
    ], "wired": {
        "triggers": [{"box": "btn", "items": ["lamp"]}],
        "effects": [{"box": "tog", "options": [0], "items": ["lamp"]}]
    }});
    client.page_replies_json(ENDPOINT, 200, &content_response(plan));
    assert_eq!(client.plugin().wired.boxes(), 2);
    assert_eq!(client.plugin().wired_dropped, 0);
    client.open(Agent::PANEL).click("Copy preset");
    let expected = r#"{"furni":[{"id":1,"className":"wf_trg_click_furni","location":{"x":0,"y":5,"z":0},"rotation":0},{"id":2,"className":"wf_act_toggle_state","location":{"x":0,"y":5,"z":0.01},"rotation":0},{"id":3,"className":"lamp_1","location":{"x":2,"y":2,"z":0},"rotation":0}],"wired":{"conditions":[],"effects":[{"wiredId":2,"options":[0],"config":"","items":[3],"secondItems":[],"furniSources":[100],"userSources":[],"variableIds":[],"delay":0}],"triggers":[{"wiredId":1,"options":[],"config":"","items":[3],"secondItems":[],"furniSources":[100],"userSources":[],"variableIds":[]}],"addons":[],"selectors":[],"variables":[],"variables_map":{}}}"#;
    assert!(client.did(|| Clipboard.write(expected)));
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "Move the lamp");
    window.click("Send");
    let moved = json!({"reply": "Moved", "furni": [
        {"key": "btn", "code": "wf_trg_click_furni", "x": 0, "y": 5},
        {"key": "tog", "code": "wf_act_toggle_state", "x": 0, "y": 5, "z": 0.01},
        {"key": "lamp", "code": "lamp_1", "x": 2, "y": 3}
    ]});
    client.page_replies_json(ENDPOINT, 200, &content_response(moved));
    assert_eq!(client.plugin().wired.boxes(), 2);
    let removed = json!({"reply": "Removed", "furni": [
        {"key": "btn", "code": "wf_trg_click_furni", "x": 0, "y": 5},
        {"key": "tog", "code": "wf_act_toggle_state", "x": 0, "y": 5, "z": 0.01}
    ]});
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "Remove the lamp");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &content_response(removed));
    assert_eq!(client.plugin().wired.boxes(), 0);
}

#[test]
fn a_discovered_plugin_command_is_run_from_the_chat() {
    let mut client = room_with_furniture();
    client.has_plugin(PluginInfo {
        id: "robosort".to_owned(),
        name: "Robosort".to_owned(),
        description: "Sorts wired stacks".to_owned(),
        category: "building".to_owned(),
        commands: vec![PluginCommand { name: "sort".to_owned(), help: "Sorts everything".to_owned(), usage: ":sort <words>".to_owned() }],
        windows: vec!["Robosort".to_owned()],
        ..PluginInfo::default()
    });
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "Sort my wired stacks");
    window.click("Send");
    let sent = client.plugin().sent.clone();
    assert!(sent.contains("robosort | Robosort | building | Sorts wired stacks"));
    assert!(sent.contains("command :sort | Sorts everything | :sort <words>"));
    client.page_replies_json(
        ENDPOINT,
        200,
        &content_response(json!({
            "reply": "Robosort does that: press Run.",
            "command": {"plugin": "robosort", "run": ":sort all"}
        })),
    );
    assert!(client.plugin().suggestion.as_ref().is_some_and(|suggestion| suggestion.label() == "Robosort · :sort all"));
    let mut window = client.open(Agent::PANEL);
    assert!(window.shows("Robosort · :sort all"));
    window.click("Run");
    assert!(client.did(|| Plugins.invoke("robosort", "sort", "all")));
    assert!(client.plugin().command_done);
    assert!(client.open(Agent::PANEL).shows("Done"));
}

#[test]
fn a_discovered_plugin_window_is_opened_from_the_chat() {
    let mut client = room_with_furniture();
    client.has_plugin(PluginInfo {
        id: "buildkit".to_owned(),
        name: "BuildKit".to_owned(),
        description: "Exact values of each furni".to_owned(),
        windows: vec!["BuildKit".to_owned()],
        ..PluginInfo::default()
    });
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "Open BuildKit");
    window.click("Send");
    client.page_replies_json(
        ENDPOINT,
        200,
        &content_response(json!({
            "reply": "Opening BuildKit.",
            "command": {"plugin": "buildkit", "window": "BuildKit"}
        })),
    );
    assert!(client.plugin().suggestion.as_ref().is_some_and(|suggestion| suggestion.label() == "BuildKit · BuildKit"));
    let mut window = client.open(Agent::PANEL);
    window.click("Open window");
    assert!(client.did(|| Plugins.open("buildkit", "BuildKit")));
    assert!(client.plugin().command_done);
}

#[test]
fn a_floor_plan_is_shown_and_can_open_the_editor() {
    let mut client = room_with_furniture();
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "Make a raised platform at the back");
    window.click("Send");
    client.page_replies_json(
        ENDPOINT,
        200,
        &content_response(json!({
            "reply": "Here is a raised platform.",
            "floor": {"rows": [[2, 2], [0, 0]], "door": [0, 0], "door_direction": 4}
        })),
    );
    assert!(client.plugin().floor.is_some());
    let mut window = client.open(Agent::PANEL);
    assert!(window.shows("Floor plan"));
    window.click("Open floor editor");
    assert!(client.did(|| Page::FloorEditor.open()));
}

#[test]
fn a_preset_requested_as_a_file_is_saved_in_the_plugin_folder() {
    let mut client = room_with_furniture();
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "Make a corner and save it as corner.json");
    window.click("Send");
    client.page_replies_json(
        ENDPOINT,
        200,
        &content_response(json!({
            "reply": "Saved it.",
            "furni": [{"code": "sofa_blue", "x": 2, "y": 3, "rotation": 4}],
            "save": "corner.json"
        })),
    );
    assert_eq!(client.plugin().saved, "corner.json");
    assert!(client.open(Agent::PANEL).shows("Saved corner.json in this plugin's folder"));
}

#[test]
fn a_shop_lookup_shows_a_button_and_opens_the_shop() {
    let mut client = room_with_furniture();
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "Where can I buy a throne?");
    window.click("Send");
    client.page_replies_json(
        ENDPOINT,
        200,
        &content_response(json!({"reply": "It is sold in the shop.", "shop": "throne"})),
    );
    assert_eq!(client.plugin().shop.as_deref(), Some("throne"));
    client.when(|| Shop.open_furni("throne"), true);
    let mut window = client.open(Agent::PANEL);
    assert!(window.shows("Shop · throne"));
    assert!(window.shows("Open in shop"));
    window.click("Open in shop");
}

#[test]
fn a_room_value_request_prices_the_room_furniture() {
    let mut client = room_with_furniture();
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "How much is my room worth?");
    window.click("Send");
    client.page_replies_json(
        ENDPOINT,
        200,
        &content_response(json!({"reply": "Checking the marketplace prices.", "room_value": true})),
    );
    {
        let report = client.plugin().value_report.as_ref().expect("a value report");
        assert!(report.items.iter().any(|item| item.code == "sofa_blue"));
    }
    client.happens(MarketPrices {
        name: "Blue sofa".to_owned(),
        class: "sofa_blue".to_owned(),
        average: 120,
        lowest: 99,
        offers: 3,
        days: Vec::new(),
    });
    assert!(client.plugin().value_report.as_ref().is_some_and(|report| report.done));
    let mut window = client.open(Agent::PANEL);
    assert!(window.shows("Room value"));
    assert!(window.shows("Estimated total: 120 credits"));
}

#[test]
fn another_idea_asks_the_model_again_for_a_new_design() {
    let mut client = room_with_furniture();
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "A cosy corner");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &response("First plan", &[("sofa_blue", 2, 3, 4)]));
    assert_eq!(client.plugin().answer, "First plan");
    let mut window = client.open(Agent::PANEL);
    window.click("Another idea");
    assert!(client.plugin().asking);
    assert!(client.plugin().sent.contains("another idea"), "{}", client.plugin().sent);
    assert_eq!(client.plugin().answer, "First plan", "the first plan stays until the new one arrives");
    client.page_replies_json(ENDPOINT, 200, &response("Second plan", &[("sofa_blue", 0, 0, 0)]));
    assert_eq!(client.plugin().answer, "Second plan");
    assert_eq!(client.plugin().turns.len(), 2);
    assert_eq!(client.plugin().pieces[0].x, 0);
}

#[test]
fn pieces_that_are_not_available_are_named() {
    let mut client = room_with_furniture();
    client.has_furni("sofa_blue");
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "Add sofas and a table");
    window.click("Send");
    client.page_replies_json(
        ENDPOINT,
        200,
        &response(
            "Here",
            &[
                ("sofa_blue", 1, 1, 0),
                ("sofa_blue", 2, 1, 0),
                ("sofa_blue", 3, 1, 0),
                ("table_missing", 0, 0, 0),
                ("plant", 9, 9, 0),
            ],
        ),
    );
    assert_eq!(client.plugin().missing, vec![("sofa_blue".to_owned(), 1), ("table_missing".to_owned(), 1)]);
    let mut window = client.open(Agent::PANEL);
    assert!(window.shows("Not enough in the room, inventory or Builders Club: 1 x sofa_blue, 1 x table_missing"));
}

#[test]
fn a_piece_on_the_door_is_warned() {
    let mut client = room_with_furniture();
    client.change_room(|room| {
        room.door = Some(plugins::objects::Tile { x: 3, y: 4 });
    });
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "Put a plant at the entrance");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &response("Done", &[("plant", 3, 4, 0)]));
    assert!(client.plugin().door_blocked);
    assert!(client.open(Agent::PANEL).shows("A piece is on the door tile; leave it free to walk in."));
}

#[test]
fn every_wired_recipe_is_valid() {
    let guide = include_str!("wired.md");
    let mut checked = 0;
    for block in guide.split("```json").skip(1) {
        let json = block.split("```").next().unwrap_or_default();
        let value: serde_json::Value = serde_json::from_str(json).expect("a recipe is JSON");
        let mut allowed: BTreeMap<String, i32> = BTreeMap::new();
        for piece in value["furni"].as_array().expect("pieces") {
            let code = piece["code"].as_str().expect("a code").to_owned();
            *allowed.entry(code).or_default() += 1;
        }
        let parsed = plan::parse(json, 32, 32, &allowed, &[]);
        assert_eq!(parsed.dropped, 0, "recipe drops pieces: {json}");
        assert_eq!(parsed.wired_dropped, 0, "recipe drops wired boxes: {json}");
        checked += 1;
    }
    assert!(checked >= 11, "expected recipes, found {checked}");
}

#[test]
fn the_sent_message_shows_at_once_and_the_field_empties() {
    let mut client = room_with_furniture();
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "A cosy corner");
    window.click("Send");
    assert!(client.plugin().asking);
    assert!(client.plugin().prompt.is_empty());
    let mut window = client.open(Agent::PANEL);
    assert!(window.shows("A cosy corner"));
    assert!(window.shows("Thinking…"));
    client.page_replies_json(ENDPOINT, 200, &response("First plan", &[("sofa_blue", 2, 3, 4)]));
    assert_eq!(client.plugin().turns.len(), 1);
}

#[test]
fn chats_are_kept_on_the_left_and_can_be_opened_and_deleted() {
    let mut client = room_with_furniture();
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "First question");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &response("First answer", &[("sofa_blue", 2, 3, 4)]));
    client.open(Agent::PANEL).click("New chat");
    assert!(client.plugin().turns.is_empty());
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "Second question");
    window.click("Send");
    client.page_replies_json(ENDPOINT, 200, &response("Second answer", &[("sofa_blue", 0, 0, 0)]));
    assert_eq!(client.plugin().chats.len(), 2);
    let mut window = client.open(Agent::PANEL);
    assert!(window.shows("First question"));
    assert!(window.shows("Second question"));
    client.open(Agent::PANEL).click("First question");
    assert_eq!(client.plugin().turns.len(), 1);
    assert_eq!(client.plugin().turns[0].reply, "First answer");
    client.open(Agent::PANEL).click("Delete chat");
    assert_eq!(client.plugin().chats.len(), 1);
    assert!(client.plugin().turns.is_empty());
}

#[test]
fn every_provider_points_to_its_own_endpoint() {
    assert_eq!(Source::OpenCodeGo.chat_url(), "https://opencode.ai/inference/go/openai/v1/chat/completions");
    assert_eq!(Source::OpenCodePay.chat_url(), "https://opencode.ai/inference/openai/v1/chat/completions");
    assert_eq!(Source::Anthropic.chat_url(), "https://api.anthropic.com/v1/messages");
    assert_eq!(Source::OpenAi.chat_url(), "https://api.openai.com/v1/chat/completions");
    assert_eq!(Source::OpenRouter.chat_url(), "https://openrouter.ai/api/v1/chat/completions");
    assert_eq!(Source::Groq.chat_url(), "https://api.groq.com/openai/v1/chat/completions");
    assert_eq!(Source::Mistral.chat_url(), "https://api.mistral.ai/v1/chat/completions");
    assert_eq!(Source::DeepSeek.chat_url(), "https://api.deepseek.com/v1/chat/completions");
    assert_eq!(Source::Gemini.chat_url(), "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions");
    assert_eq!(Source::Ollama.chat_url(), "http://127.0.0.1:11434/v1/chat/completions");
    assert_eq!(Source::LmStudio.chat_url(), "http://127.0.0.1:1234/v1/chat/completions");
    assert_eq!(Source::LlamaCpp.chat_url(), "http://127.0.0.1:8080/v1/chat/completions");
    assert_eq!(Source::ClaudeCode.chat_url(), "http://127.0.0.1:3456/v1/chat/completions");
    assert!(Source::Ollama.is_local() && !Source::Ollama.needs_key() && Source::OpenAi.needs_key());
}

#[test]
fn an_anthropic_answer_is_read_and_shown() {
    let mut client = Client::with(Agent {
        api_key: "test-key".to_owned(),
        source: Source::Anthropic,
        model: "claude-test".to_owned(),
        ..Default::default()
    });
    client.change_room(|room| {
        room.width = 6;
        room.length = 6;
    });
    client.room_has("sofa_blue");
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "A cosy corner");
    window.click("Send");
    let body = json!({"content": [{"type": "text", "text": "{\"reply\":\"Cosy\",\"furni\":[{\"code\":\"sofa_blue\",\"x\":1,\"y\":1,\"rotation\":0}]}"}]});
    client.page_replies_json("https://api.anthropic.com/v1/messages", 200, &body.to_string());
    assert_eq!(client.plugin().answer, "Cosy");
    assert_eq!(client.plugin().pieces.len(), 1);
}

#[test]
fn the_furniture_index_describes_pieces_in_the_prompt() {
    let mut client = Client::with(Agent { api_key: "test-key".to_owned(), ..Default::default() });
    client.change_room(|room| {
        room.width = 6;
        room.length = 6;
    });
    client.room_has("CFC_100_coin_gold");
    client.has_furni("bottle");
    let mut window = client.open(Agent::PANEL);
    window.write("Describe the room you want", "What is this piece?");
    window.click("Send");
    let sent = &client.plugin().sent;
    assert!(sent.contains("Gold coin with embossed Chinese characters"));
    assert!(sent.contains("Green glass bottle with white label"));
    assert!(sent.contains("tags: living room, asian"));
}

#[test]
fn the_furniture_index_has_colors_tags_and_variants() {
    let entry = furni_db::find("CFC_100_coin_gold").expect("in index");
    assert_eq!(entry.size, "1x1");
    let detail = entry.detail();
    assert!(detail.contains("colors: yellow, brown, orange"));
    assert!(detail.contains("tags: living room, asian"));
    assert!(detail.contains("rotations: 0, 2, 4, 6"));
    let wall = furni_db::find("classic1_wall1").expect("in index");
    assert!(wall.detail().contains("state 1: Front view of closed door"));
    assert!(furni_db::find("not_a_real_code").is_none());
}
