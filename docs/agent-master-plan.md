# Agent plan

Updated: 2027-01-02.

Agent is a chat and skills shell for designing rooms. The AI connection and its keys live in Rustbbo (\`Ai\`); Agent only sends its instructions, the room snapshot and its own tools. Complex room actions are offered by other plugins with \`#[tool(shared)]\` (phase 4 of Rustbbo's \`docs/assistant.md\`).

## Status

- **Native AI**: Agent uses the services the player connected in **AI for plugins**. It never sees a key and does not store provider configuration.
- **Room design**: validated blueprints, floor previews, wired recipes, heights, missing-piece counts and door warnings.
- **Presets**: copies a G-Presets JSON and can save it in \`agent.data\`.
- **Marketplace**: price lookup, shop page button, room value estimate and a follow-up answer from the same AI.
- **Shared tools**: other plugins share tools with \`#[tool(shared)]\`. The client asks the player to accept each plugin pair once, then attaches the tool to Agent's talk. The owner plugin runs it with its own permissions. Agent does not hardcode a plugin catalogue, does not send chat and does not move, use or place furniture itself.
- **Translations**: nine languages.

## Non-goals

- No provider forms, API keys or local model bridges inside Agent.
- No hardcoded list of other plugins or commands.
- No physical building, placement, use or movement of furniture by Agent.
- No chat messages (\`speak\` is never requested).

## Next

- Keep the skill files current with demo checks in \`docs/agent-evals.md\`.
- Improve room design, wired recipes and the furniture index from real demo cases and the cited fan sources.
- Marketplace offers stay read-only until a confirmed client API exists (\`docs/market-offers-api.md\`).
