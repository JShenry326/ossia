# ossia-library

The library owns durable score state in one local data directory: source files, snapshots, metadata, edit ownership, versions, jobs and recoverable operations. It calls an `EngineBackend` supplied by its owner; it does not run the backend scheduler or expose a transport.

## Storage and ownership

`Library::open` holds an OS lock for its lifetime. SQLite tracks documents and metadata while `documents/<documentId>/score.ly` is the public, mutable source. Snapshot content is gzip-compressed and addressed by the SHA-256 of its uncompressed bytes. Engine artifacts live in a separate cache namespace. The database schema and its relationships are in [`src/schema.sql`](src/schema.sql).

A document's current file and its version head are distinct. Outside tools may modify the public file, producing a dirty workspace; observing a file does not create a version. Original import data and committed versions have different retention requirements from regenerable jobs and renders.

A new library carries `seeds/starter-scores.pending` until the embedded starter manifest has imported. Existing libraries are never backfilled; interrupted batches skip entries whose initial source is already present.

## Portable scores

A version 2 `.ossia` file is a ZIP archive. [ScorePackage](src/snapshot.rs)
captures an immutable workspace, saved version or completed job for export.
Drag transfers use the same encoding. The website serves basic packages.

Every package contains `score.ly` (the selected UTF-8 source, byte for byte)
and `manifest.json`. The manifest requires `version: 2`, a bilingual `title`
with `zh` and `en` fields, the SHA-256 `sourceHash` of `score.ly`, and an
`instruments` map. Optional flags independently select additional entries.

| Flag          | Current source                                         | Included versions                                              |
| ------------- | ------------------------------------------------------ | -------------------------------------------------------------- |
| `annotations` | `annotations.json` contains annotation groups          | `history/annotations/<seq>.json`                               |
| `drawing`     | `drawing.json` contains freehand strokes               | `history/drawings/<seq>.json`                                  |
| `history`     | `history/versions.json` lists versions in parent order | `history/sources/<hash>.ly` holds each distinct earlier source |

Annotation groups retain text, targets and boxes. The receiver derives
source spans and printed regions from those targets and its local engraving.
Editing marks in a workspace that matches the latest saved version also
updates that version’s marks. Earlier versions retain their own marks even
when their source is identical.

History ends at the selected version. Its `selectedVersion` sequence number
points to the final history item, which uses the root marks. A draft can
include all saved versions, each with independent marks. A source matching
`sourceHash` always refers to `score.ly`. A package omits history when the
source has no saved versions. Job snapshots support only basic packages.
The archive excludes original import files, device settings, practice state,
render artifacts and local document and version IDs.

The [reader](src/snapshot/codec.rs) requires a single-disk ZIP with no archive
comment. It checks declared entries, CRCs, source hashes and version order.
Both the file and its expanded entries are limited to 2 GiB in total, with
at most 32,768 ZIP entries and 32,768 versions, even when revisions reuse a
source. Each source is limited to 16 MiB and each JSON entry to 64 MiB.

At submission, a package export pins a read-only SQLite snapshot of the
score. The worker stages the selected history under private temporary names
and releases the read transaction before compression. Progress counts
versions during preparation and uncompressed bytes during packaging.
Cancellation is checked between revisions and in 128 KiB chunks during
compression and decompression.

[Offline import](src/snapshot/import.rs) compares the current source in
active documents and only the categories included in the package. Matching
documents keep their titles, instruments and local state. Different content
creates a separate document. A drag transfer always creates a copy. Each
new document receives new local IDs and uses the selected source as its
initial input. Failed compilation leaves an editable draft.

## Practice state

Opening a version 4 library upgrades it to schema 5 in a transaction. Older
builds limited to schema 4 cannot open it afterward. To test a downgrade,
use a separate copy made while the old backend is stopped.

The document owns tempo, volume, metronome and minimap preferences. Render
keys scope view positions, loops, annotations and archived ink. Historical
views can save their own viewport, loop, annotations and ink for a specific version. An explicit
clear remains a stored value so migration from another browser cannot revive
it. These writes leave the source, modification time and version history alone.

The current drawing uses its existing revision guard. Changing the active
render saves the outgoing strokes and installs the incoming drawing in one
transaction. The original website snapshot stays private to the library,
including items that could not safely be mapped onto the local engraving.

Direct opens and downloaded files compare the verified LilyPond source
with current workspaces. Several documents can share a publication slug when
the score changes locally or on the site. Each new online import records its
origin and pending practice snapshot in the document transaction. Moving a
copy to the trash keeps both. Purging the document removes them.

## Edit, check and commit

An edit capability identifies the owner of an active edit. Source writes require that capability, the expected source hash and, for range edits, the expected original text. Batched ranges must not overlap. Unknown workspace changes require explicit adoption.

A check captures the source snapshot when queued and later compiles those captured bytes, even if `score.ly` changes meanwhile. A successful check associated with the active edit records a receipt; committing requires a matching receipt, head and current source. A preview check without the edit capability does not authorize a commit. See [`src/workflow.rs`](src/workflow.rs) and [`src/recovery.rs`](src/recovery.rs).

## Crash recovery and history

File-changing operations journal an intent in SQLite, atomically replace the public file, then finalize the database state. On reopening, recovery compares the file and expected hashes: it can complete or cancel an interrupted intent, or report a conflict while preserving the file. Interrupted edits require their capability to resume; ending an edit preserves the source, while discard is a separate guarded action.

Restoring a version appends a new history entry after checking the workspace and rendering the selected snapshot. Hash checks detect observed conflicts but cannot provide compare-and-swap against an external editor that ignores this protocol.

## Derived data and maintenance

Render keys include document identity as well as source, engine build and options. Evidence is derived from immutable snapshots and cached separately from version history. [`src/storage_manager.rs`](src/storage_manager.rs) defines retention and cache cleanup; automatic maintenance targets regenerable data, not public sources or committed versions.

## Checks

```sh
cargo test -p ossia-library
```

Native integration tests are opt-in and require a prepared LilyPond root.
