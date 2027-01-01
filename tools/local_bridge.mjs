import { createServer as createHttpServer } from "node:http";
import { spawn } from "node:child_process";
import { pathToFileURL } from "node:url";

const DEFAULT_PORT = 3456;
const DEFAULT_HOST = "127.0.0.1";
const DEFAULT_MODEL = "claude-code";
const DEFAULT_TIMEOUT = 300;
const MOST_BODY = 1024 * 1024;
const BASE_ARGS = ["-p", "--output-format", "json", "--no-session-persistence"];

export function parseArgs(argv) {
  const options = { port: DEFAULT_PORT, host: DEFAULT_HOST, model: DEFAULT_MODEL, timeout: DEFAULT_TIMEOUT, claude: "claude" };
  for (let at = 0; at < argv.length; at += 1) {
    const flag = argv[at];
    const value = argv[at + 1];
    if (flag === "--port" && value) {
      options.port = Number(value);
      at += 1;
    } else if (flag === "--host" && value) {
      options.host = value;
      at += 1;
    } else if (flag === "--model" && value) {
      options.model = value;
      at += 1;
    } else if (flag === "--timeout" && value) {
      options.timeout = Number(value);
      at += 1;
    } else if (flag === "--claude" && value) {
      options.claude = value;
      at += 1;
    }
  }
  return options;
}

export function composePrompt(messages) {
  const parts = [];
  for (const message of messages ?? []) {
    if (message?.role === "system") {
      continue;
    }
    const role = message?.role === "assistant" ? "Assistant" : "User";
    const content = typeof message?.content === "string" ? message.content : "";
    parts.push(role + ": " + content);
  }
  return parts.join("\n\n");
}

export function systemOf(messages) {
  return (messages ?? [])
    .filter((message) => message?.role === "system" && typeof message?.content === "string")
    .map((message) => message.content)
    .join("\n\n");
}

export function claudeArgs(model, modelId) {
  const args = [...BASE_ARGS];
  if (model && model !== modelId) {
    args.push("--model", model);
  }
  return args;
}

export function runClaude(prompt, system, model, modelId, binary, timeoutSeconds) {
  return new Promise((resolve, reject) => {
    const args = claudeArgs(model, modelId);
    if (system.trim()) {
      args.push("--system-prompt", system);
    }
    const child = spawn(binary, args, { stdio: ["pipe", "pipe", "pipe"], windowsHide: true, shell: false });
    let out = "";
    let err = "";
    const timer = setTimeout(() => {
      child.kill();
      reject(new Error("claude took longer than " + timeoutSeconds + " seconds"));
    }, Math.max(1, timeoutSeconds) * 1000);
    child.stdout.on("data", (chunk) => {
      out += chunk;
    });
    child.stderr.on("data", (chunk) => {
      err += chunk;
    });
    child.on("error", (error) => {
      clearTimeout(timer);
      reject(error);
    });
    child.on("close", (code) => {
      clearTimeout(timer);
      if (code !== 0) {
        reject(new Error(err.trim() || "claude exited with " + code));
        return;
      }
      try {
        const parsed = JSON.parse(out.trim());
        if (parsed.is_error) {
          reject(new Error(String(parsed.result ?? "claude answered with an error")));
          return;
        }
        const result = typeof parsed.result === "string" ? parsed.result : "";
        if (!result.trim()) {
          reject(new Error("claude answered nothing"));
          return;
        }
        resolve(result);
      } catch {
        reject(new Error("claude did not answer JSON"));
      }
    });
    child.stdin.end(prompt);
  });
}

function sendJson(response, status, payload) {
  const body = JSON.stringify(payload);
  response.writeHead(status, {
    "content-type": "application/json",
    "content-length": Buffer.byteLength(body),
    "access-control-allow-origin": "*",
    "access-control-allow-methods": "GET, POST, OPTIONS",
    "access-control-allow-headers": "content-type, authorization",
  });
  response.end(body);
}

export function createServer({ modelId = DEFAULT_MODEL, timeout = DEFAULT_TIMEOUT, run = null } = {}) {
  const runPrompt = run ?? ((prompt, system, model) => runClaude(prompt, system, model, modelId, "claude", timeout));
  return createHttpServer((request, response) => {
    const address = new URL(request.url ?? "/", "http://127.0.0.1");
    if (request.method === "OPTIONS") {
      response.writeHead(204, {
        "access-control-allow-origin": "*",
        "access-control-allow-methods": "GET, POST, OPTIONS",
        "access-control-allow-headers": "content-type, authorization",
        "access-control-max-age": "600",
      });
      response.end();
      return;
    }
    if (request.method === "GET" && address.pathname === "/v1/models") {
      sendJson(response, 200, { object: "list", data: [{ id: modelId, object: "model" }] });
      return;
    }
    if (request.method === "POST" && address.pathname === "/v1/chat/completions") {
      let body = "";
      let tooBig = false;
      request.setEncoding("utf8");
      request.on("data", (chunk) => {
        body += chunk;
        if (body.length > MOST_BODY) {
          tooBig = true;
          request.destroy();
        }
      });
      request.on("end", async () => {
        if (tooBig) {
          return;
        }
        let asked;
        try {
          asked = JSON.parse(body);
        } catch {
          sendJson(response, 400, { error: { message: "The request is not JSON" } });
          return;
        }
        const messages = Array.isArray(asked.messages) ? asked.messages : [];
        const model = typeof asked.model === "string" && asked.model.trim() ? asked.model.trim() : modelId;
        try {
          const answer = await runPrompt(composePrompt(messages), systemOf(messages), model);
          sendJson(response, 200, {
            id: "chatcmpl-local",
            object: "chat.completion",
            created: Math.floor(Date.now() / 1000),
            model,
            choices: [{ index: 0, message: { role: "assistant", content: answer }, finish_reason: "stop" }],
          });
        } catch (error) {
          sendJson(response, 502, { error: { message: String(error?.message ?? error) } });
        }
      });
      return;
    }
    sendJson(response, 404, { error: { message: "Not found" } });
  });
}

const isMain = process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href;
if (isMain) {
  const options = parseArgs(process.argv.slice(2));
  const server = createServer({
    modelId: options.model,
    timeout: options.timeout,
    run: (prompt, system, model) => runClaude(prompt, system, model, options.model, options.claude, options.timeout),
  });
  server.listen(options.port, options.host, () => {
    console.log("Local bridge for Agent at http://" + options.host + ":" + options.port + "/v1 (model " + options.model + ")");
  });
}
