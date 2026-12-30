# Ossia guide

Ossia edits one self-contained LilyPond file locally.

Read the relevant chapters with `ossia_guide`. Resolve links relative to the
containing document.

## Capability index

- [MCP and CLI](guide/mcp-cli.md) — transport fallback and schema lookup.
- [Skills](guide/skills.md) — conflicts and management limits.
- [Create and edit](guide/editing.md) — scaffolds, instruments, selections,
  annotations, drawings, edit sessions, titles, LilyPond and Jianpu.
- [Import and transcription](guide/import.md) — input formats, part selection,
  model services, confirmation and recovery.
- [Evidence and checks](guide/evidence.md) — written and performed music,
  expectations, references and commit eligibility.
- [History and deletion](guide/library.md) — restoration, trash and deletion.
- [Rendering and output](guide/output.md) — locate a passage, crop measures or
  systems, export files and check fidelity.
- [Operations](guide/operations.md) — jobs, progress and update status.

## Task fit

Run only the operations needed for the requested outcome. Examples do not
set musical or layout defaults. Use expectations or reference comparisons
only when the request, supplied artifact or target version establishes the
expected result.

Before writing a parser or image script, check the relevant chapter for
Ossia tools that can read the input, inspect the music or render the passage.

## Update notices

When `ossia_status.update.state` is `found` or `ready` and `stale` is false,
briefly mention the new version after the task and suggest the About page. If
`ossia_status.dependencyUpdates` is nonempty, briefly mention the dependencies,
their described uses and indicated settings pages. Combine both notices when applicable.
Do not proactively mention other application update states or update
dependencies without a user request.
For details and other states, see [Operations](guide/operations.md).

## Score links

`ossia_list` items and `ossia_context.document` include `url`, a stable
`scores?documentId=…` link with no credential that survives restarts. Include
the link in the final reply for any task about a score; the host decides whether
it opens in an in-app or external browser. Without a specific document,
`ossia_status.runtime.webBaseUrl` is the library landing page.

## Evidence selection

For a passage, [choose the score state](guide/library.md), then use
[score evidence](guide/evidence.md) for written notes and playback. Use
[layout and crops](guide/output.md) for placement, lyrics and markings.
Read the original image or PDF when transcribing. Never infer pitch from
Ossia preview pixels. Explain any gaps in the evidence.

## User-facing responses

Use score titles and musical language. Describe saved changes as new versions.
Share score URLs and output paths as returned, including any embedded IDs.
Omit standalone identifiers and hashes unless requested. Always keep `editId`
private.

Report what changed, what was checked, whether a version was saved, output
files and any consequences such as cleared annotations.

When an Ossia capability limitation prevents the requested result, explain the
limitation and any practical workaround, and suggest reporting it to the
developers at https://github.com/micooz/ossia/issues. Describe uncertainty if
the cause is not confirmed; do not present a suspected limitation as a fact.
