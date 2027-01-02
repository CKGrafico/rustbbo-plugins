# Agent roadmap

## Done

- **Native AI**: migration from plugin-owned providers to Rustbbo's \`Ai\` area; keys and services live in the client.
- **Shared tools**: replaced the old plugin discovery and command suggestion with \`#[tool(shared)]\` from running plugins.
- **Room design**: furniture index, history notes, design guide, wired catalogue and recipes, floor preview and preset export.
- **Marketplace**: price cards, charts, shop button and room value.
- **Chat**: saved chats, suggestions, metrics, blueprint preview and bot animations.
- **Packaging**: \`cargo plugin check\` in nine languages and demo screenshots.

## Open

- Quality passes from \`docs/agent-evals.md\` in demo.
- Better shared-tool scenarios as other plugins expose their tools.
- Confirmed marketplace offers API (\`docs/market-offers-api.md\`).

## Repository split

- \`rustbbo-plugins\`: Agent plugin, skills, docs and pictures.
- \`rustbbo\`: native AI (\`Ai\` area) and plugin shared tools (phase 4 of \`docs/assistant.md\`).
