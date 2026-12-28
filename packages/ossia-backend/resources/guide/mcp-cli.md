# MCP and CLI

Use MCP when available. If its tools are unavailable or the MCP server cannot
connect, use the CLI command bound to this instance in the installed Skill.
Ossia publishes `<data-root>/ossia` on macOS and `<data-root>\ossia.exe` on
Windows at startup. Keep `--home` and any resource options from that command so
both transports address the same library.

CLI subcommands drop `ossia_` and use kebab case. For example,
`ossia_write_source` becomes `write-source`. Most operations take one JSON
object matching the MCP input schema. Three commands use different syntax.

- `guide [--document <path>]`
- `model-services [--all] [--id <id>]`
- `status` takes no arguments.

Use `<command> --help` for CLI syntax. `ossia schema <command>` accepts either
the CLI or MCP name and returns the tool description and input schema.
Inspect the returned JSON for output fields. For example, submitting a job
returns `state` directly, while polling with `job` returns `job.state`.

Score operations start the backend on demand. Schema lookup and offline
diagnostics (`doctor`) work without starting it.

An operation error does not mean MCP is unavailable. If a write loses its
response, inspect current state before retrying through another transport.
