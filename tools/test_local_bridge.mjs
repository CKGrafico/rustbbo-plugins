import test from "node:test";
import assert from "node:assert/strict";
import { composePrompt, systemOf, claudeArgs, createServer } from "./local_bridge.mjs";

function withServer(options, run) {
  return new Promise((resolve) => {
    const server = createServer({ ...options, run });
    server.listen(0, "127.0.0.1", () => resolve(server));
  });
}

function urlOf(server, path) {
  const address = server.address();
  return "http://127.0.0.1:" + address.port + path;
}

test("composes the prompt and keeps the system message apart", () => {
  const messages = [
    { role: "system", content: "You design rooms." },
    { role: "user", content: "A cafe" },
    { role: "assistant", content: "{\"reply\":\"ok\"}" },
    { role: "user", content: "More plants" },
  ];
  assert.equal(systemOf(messages), "You design rooms.");
  assert.equal(composePrompt(messages), "User: A cafe\n\nAssistant: {\"reply\":\"ok\"}\n\nUser: More plants");
});

test("maps the model only when it is not the bridge one", () => {
  assert.deepEqual(claudeArgs("claude-code", "claude-code"), ["-p", "--output-format", "json", "--no-session-persistence"]);
  assert.deepEqual(claudeArgs("sonnet", "claude-code"), ["-p", "--output-format", "json", "--no-session-persistence", "--model", "sonnet"]);
});

test("lists its model and answers a chat completion", async () => {
  let seen = null;
  const server = await withServer({ modelId: "claude-code" }, async (prompt, system, model) => {
    seen = { prompt, system, model };
    return "{\"reply\":\"hi\"}";
  });
  try {
    const listed = await fetch(urlOf(server, "/v1/models")).then((response) => response.json());
    assert.deepEqual(listed.data.map((item) => item.id), ["claude-code"]);
    const answer = await fetch(urlOf(server, "/v1/chat/completions"), {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ model: "claude-code", messages: [{ role: "system", content: "sys" }, { role: "user", content: "hello" }] }),
    }).then((response) => response.json());
    assert.equal(answer.choices[0].message.content, "{\"reply\":\"hi\"}");
    assert.deepEqual(seen, { prompt: "User: hello", system: "sys", model: "claude-code" });
  } finally {
    server.close();
  }
});

test("reports a failing run and bad input as errors", async () => {
  const server = await withServer({}, async () => {
    throw new Error("claude is not installed");
  });
  try {
    const bad = await fetch(urlOf(server, "/v1/chat/completions"), { method: "POST", body: "not json" });
    assert.equal(bad.status, 400);
    const failed = await fetch(urlOf(server, "/v1/chat/completions"), {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ messages: [{ role: "user", content: "hi" }] }),
    });
    assert.equal(failed.status, 502);
    assert.match((await failed.json()).error.message, /not installed/);
  } finally {
    server.close();
  }
});
