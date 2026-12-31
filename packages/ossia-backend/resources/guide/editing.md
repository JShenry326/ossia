# Create and edit

## Create a score

Establish the requested music and instruments. Copy an applicable starter source
below to the host workspace and adjust it to create a self-contained `.ly` file.
Import it using [Import and transcription](import.md). A successful import creates
the document and its initial version; begin an edit only if changes remain.

## Score scaffolds

The installed Ossia skill keeps starter sources under `references/` beside its
`SKILL.md`:

- `references/piano.ly`: two-staff piano skeleton.
- `references/single-staff.ly`: single-staff example.
- `references/guitar-tab.ly`: guitar tablature with string and fret indications.
- `references/jianpu.ly`: two-staff Jianpu example.
- `references/chinese-ensemble.ly`: Chinese chamber ensemble skeleton (winds, plucked, bowed).

Take clef, key, octave, time, instruments and paper size from the request.
Scaffolds other than Jianpu use LilyPond's default A4 portrait layout.

## Instrumental parts

For a new part, check the player's range, clef and written pitch against
the sounding music. A General MIDI program identifies a sound; non-GM sample
banks (such as `Ukulele` / `尤克里里`, `Erhu` / `二胡` and `Guzheng` / `古筝`)
select their dedicated recordings when paired with a matching `instrumentName`
(or `\header { instrument = ... }`) and a compatible GM `midiInstrument` fallback
(or no `midiInstrument`). Verify any
transposition separately before handing the part to a player. When adding
instruments, preserve the ensemble's pickup, meter changes and rehearsal
marks. For extracting parts from MIDI or audio, see [Import and transcription](import.md).

Keep unpitched parts out of pitch transposition and Jianpu conversion.
When editing a selection, identify the part, voice and measure before
changing notes. Preserve simultaneous notes outside the selection.

## Selections

Selections are shared by a document's browser tabs. Refresh `ossia_context`
before using retained source spans.

Selecting a note includes its complete tie chain and attached ornaments,
articulations and fingerings. Their regions are separate source objects; inspect
every region before editing. Shared stem or beam coloring does not select
neighboring pitches. Slurs and dynamics remain separate targets. A reused source
object can affect several printed locations. Generated clefs and signatures have
an empty `spans` list and a zero-width `insertionAnchor` inside their owning
music body; read the surrounding source before inserting an explicit command.

## Annotations

For annotation requests without an identified score, use available conversation
clues first; otherwise, use `ossia_list` and check recently added or modified
scores with `ossia_context` one at a time. List pages are ordered by creation,
not modification. Recency is only a clue: adding an annotation does not update the
score's modification time. Continue searching when the request calls for a
complete inventory or the target remains unclear. Do not claim other scores have
no annotations without checking them.

`selection.annotations` contains user-authored change requests with stable IDs,
text and their clicked targets; `annotationRegions` provides the source spans
affected by those targets, including attached marks. Treat annotation text as part
of the user's intent: when asked to view annotations, carry out clear, actionable
requests unless the user explicitly asks only to review them. Ask about material
ambiguities. Any source-hash change clears the shared selection and all
annotations, so capture what is needed before editing; if further work needs them,
ask the user to select and annotate again after editing.

## Freehand drawing data

Drawing edits do not create score versions. Two versions with identical
source can have different drawings. For historical ink, [export the requested
version](output.md). When copying, check the destination layout and use its
current drawing revision. After a conflict, reread the destination drawing.

Stroke pages start at 1. Each stroke needs at least one point. Coordinates
range from 0 to 1 inclusive. Width is a fraction of page width in (0, 1].

## Edit an existing score

1. Identify the score and refresh `ossia_context` before calling `ossia_edit`.
   Use the current head and workspace hash, even if you authored the original.
2. Keep highlights aligned with the work. Use page highlights for whole-score
   changes and update the focus before switching local targets. Highlights
   do not restrict writes.
3. Use spans returned by `ossia_read_source`. Never calculate byte offsets or
   edit the managed file directly. Reserve whole-source replacement for a
   deliberate rewrite.
4. After `ossia_write_source`, check the returned hash in the same edit with
   `ossia_check`. Inspect [verification](evidence.md) and
   [render the affected passage](output.md) from that check. Check adjacent
   measures if the edit can shift later notes or change a shared marking.
   Repeat writes and checks within the edit without reimporting drafts.
5. Call `ossia_commit` only after an explicit check passes, including requested
   verification. A completed job or automatic preview alone is insufficient.
   On conflict, refresh context before deciding how to proceed.

## Edit sessions

Ending an edit preserves the draft. Discard only with explicit authorization.
After a backend restart, refresh context and resume interrupted work with the
original `editId`. The workspace and score URL survive the restart.

## Library title

Use `ossia_update_metadata` to change the library name, including during an
active edit. To change the title printed on the score, edit the LilyPond
`\header` field through the source workflow instead.

## LilyPond reference

Use `ossia_docs` before guessing unfamiliar syntax, octave rules, engraving
commands or layout properties. Search accepts some Chinese terms such as 八度,
时值 and 谱号. Identifiers split at punctuation, so prefer the shortest
distinctive command or property name. `ossia_status.documentation` reports a
missing or damaged package; score editing remains available.

Outside `\relative`, a plain `c` is C3 and `c'` is middle C. Do not infer an
octave from note names; verify the performed pitches. Official examples may use
includes, multiple files or LilyPond features outside Ossia's verified analysis
subset. Use a check to verify the actual result.

## Text and chord symbols

Use markup for visual labels such as Roman numerals. Chord mode can add MIDI
notes. For visual-only chord symbols, remove the performer from `ChordNames`:

```lilypond
\new ChordNames \with {
  alignAboveContext = "upper"
  \remove "Staff_performer"
} \chordmode { c1 }
```

For visual-only changes, [compare playback](evidence.md) against the pre-edit state
and inspect the rendered region for spelling, staff assignment and placement.

## Jianpu

Put `% ossia:notation=jianpu` on the first line and retain it in subsequent
edits. Keep the music intact when switching notation.

- To preserve the score's link and history, [edit in place](#edit-an-existing-score).
- For a separate score, export the chosen version as `ly`, add the declaration
  to the copy and import it under a distinct title.

When preserving the music, use the original version as a `tracks` reference
during check or import. Inspect the result after verification.

### Playback and export

Click inside a measure away from its symbols to cue playback. A LilyPond
export retains the declaration for Ossia. Standalone LilyPond prints the
original staff notation.

### Supported notation

Jianpu accepts pitched staves with aligned measures, multiple voices, and voice
changes between staves of the same `PianoStaff`. It supports grace notes,
single-level tuplets, and single- or multi-measure rests (expanding
single-measure rests to beat `0`s and rendering compressed multi-measure rests
when the source enables `\compressEmptyMeasures` or `\compressMMRests`). The
key may be any standard diatonic mode (major, minor, dorian, phrygian, lydian,
mixolydian or locrian — covering Chinese pentatonic/modal labels such as `2 = D`
and `5 = G`). Octave dots show the written pitch even inside an
octave-displacement bracket. Key changes and explicit duration scaling are
rejected. Inspect diagnostics before changing the source.
