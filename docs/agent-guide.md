# Agent guide

In `packages/ossia-backend/resources/`, keep `guide.md` as the task index and
put topic-specific guidance in `guide/*.md`. Check tool descriptions and
input schemas first. Document only what an agent cannot readily infer
from them, such as cross-tool decisions, hidden side effects, confirmation
rules, result interpretation and recovery. Avoid duplicating parameter rules,
schema examples or implementation details. Link to the owning chapter for
shared workflows.

Keep workflows usable through both MCP and CLI. Document transport
differences in `guide/mcp-cli.md` and direct CLI agents to `schema <command>`
for tool inputs and `<command> --help` for CLI syntax.
