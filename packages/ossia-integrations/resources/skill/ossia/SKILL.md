---
name: ossia
description: Create, import, arrange, edit, render, and export scores with Ossia; browse and manage the local score library.
---

# Ossia

Work with the local Ossia score library through MCP or CLI.

## Start a score task

1. Call `ossia_guide` and read its `text`. If MCP is unavailable, follow
   [CLI fallback](#cli-fallback).
2. Before opening topic guides or calling score tools, call `ossia_skills_list`
   (CLI `skills-list`). Match the request against the titles and descriptions of
   returned entries. Read each matching skill with `ossia_skills_read`
   (CLI `skills-read '{"id":"…"}'`) and follow its instructions. Check the catalog
   even when the user gives a score link or describes the task without naming a
   skill. If nothing matches, use the guide alone.
3. Call `ossia_guide` with `document` set to each relevant linked path and read
   the topic guide (CLI `guide --document <path>`). Keep using the selected skill
   on follow-up turns and check the catalog again when the task changes.

## CLI fallback

Run this instance's command and read the returned `text`.

{{OSSIA_CLI_GUIDE}}

Keep the executable path and global options. Replace only the final `guide`
with each command and its arguments. Complete the skill lookup in step 2,
then run `guide --document guide/mcp-cli.md` before reading other chapters.

Use `--help` to discover commands. Before calling an unfamiliar operation,
run `schema <command>` to check its inputs and `<command> --help` for CLI syntax.

## Capability index

- Backend, documentation health and diagnostics: `ossia_status` (CLI `doctor` for offline resources).
- Immutable version/job music evidence and measure filters: `ossia_evidence`.
- Offline LilyPond syntax reference: `ossia_docs`.
- List enabled model services: `ossia_model_services`.
- PDF page rendering, image enlargement and enhancement, audio separation: `ossia_utils`.
- MIDI input notes, instruments and timing before import: `ossia_midi_notes`.
- Inspect or repair converted candidates without publishing: `ossia_convert`.
- Library, title metadata, score creation, and import: `ossia_list`,
  `ossia_update_metadata`, `ossia_import`.
- Score link and selection context: `ossia_context`.
- Source reading and editing: `ossia_read_source`, `ossia_edit`, `ossia_write_source`.
- Validation, optional reference comparison, and version creation: `ossia_check`, `ossia_commit`.
- Page, system, staff and source-measure structure: `ossia_layout`.
- Measure and system crops, job or version exports and editable Ossia packages
  from drafts: `ossia_output`.
- Fixed-snapshot musical evidence: `ossia_job` with `section`.
- Version history and restoration: `ossia_history`, `ossia_restore`.
- Recoverable score deletion: `ossia_delete`, `ossia_trash`, `ossia_untrash`,
  `ossia_purge`.
- Background job status and cancellation: `ossia_job`.
