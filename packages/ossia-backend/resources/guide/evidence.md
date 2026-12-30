# Evidence and checks

For the edit workflow, see [Create and edit](editing.md). For rendered structure, see [Rendering and output](output.md).

## Immutable evidence and reference checks

The first `ossia_evidence` request may start a job. Later requests reuse the
report. Simultaneous source branches use stable names such as `left[1]` and
`left[2]` in source order.

Measure filters use each section's own numbering. Source measures follow
explicit bar boundaries (`|` or `\bar`) and the end of a simultaneous branch.
Performance measures follow MIDI time signatures. A source score with repeats, a pickup, an unsupported
meter map or ambiguous timing may expose `measure: null`; never treat a missing
number as measure one.

`pitchTokens` preserve the literal source note tokens, including duration and
articulation text. For pitched instruments, `pitches` predict sounding MIDI
pitches. Performance `pitchName` uses a canonical sharp spelling. Use the
source to distinguish F♯ from G♭ or to check a transposing part.

For a written event with `unpitched` sounds, match them to `pitchTokens`
in written order. The `pitches` array sorts MIDI trigger keys numerically.
For example, `<hh sn>` lists hi-hat then snare but gives keys `[38, 42]`.
Identify each sound by `id`, using `name` or `nameZh` for display. Exclude
these events from key, chord and range analysis. Compare hits by channel,
key and onset. Check the source for techniques that share a key. A short MIDI gate
alone cannot establish the written rhythm or the length of a sound’s decay.

Source evidence can be partial when the LilyPond input uses constructs outside
the verified analysis subset. `\transpose`, `\relative`, `\tempo` and
simultaneous `<< … \\ … >>` voices are handled; common non-pitch `\set`
assignments are ignored. Chord mode, repeats with unresolved expansion, semantic
includes and opaque Scheme remain conservative. A partial source report does
not make performed-note evidence unavailable.

When coverage is partial, inspect the affected source and check the available
performance events separately. If measure numbers are missing, locate the
passage by voice or track, timing and neighboring events. Follow `nextOffset`
until the requested range is covered. Preserve musical details even when
the analyzer cannot interpret them.

## Choose a comparison

Use `performance` to preserve pitches, starts and durations across edits
such as adding fingerings. Use `tracks` when track and channel assignments
must also match. Both count duplicates and measure time in quarter notes.
Missing start or duration makes a comparison unavailable.

A match leaves tempo, velocity, instrument sound and pedal use unchecked.
Verify those separately when relevant. Check spelling in the source and
[inspect the passage](output.md) for staff assignment and engraving.

Use a reference only when the user supplies or identifies one, or an existing
version is the intended baseline. Do not obtain a reference just to validate
a new score. Import a supplied reference file once and use that version for
comparisons.

## Musical checks

Explicit import/check produces SVG, source evidence and MIDI evidence when
available. Automatic previews produce SVG only. Written note tokens and performed
MIDI note-ons are different counts: repeats, ties and unused definitions matter.
`music.source` and `music.performance` report coverage separately. Unknown counts
are null, not a verified zero. MIDI time uses `{numerator, denominator}` fractions
of a quarter note; duration is key-release time and excludes pedal acoustics.

Omit empty expectations. Read track and channel identifiers from the report.
Missing timing, SMPTE and format-2 MIDI cannot pass timing conditions.

The latest explicit check supersedes earlier ones. Failed or unavailable
verification preserves preview evidence but blocks commit. Never remove an
expectation to obtain a pass. For older jobs without stored analysis, request
evidence before drawing conclusions.

## Reviewing an existing version

Choose a version from `ossia_history` and check coverage before interpreting
counts. Read source events for spelling and performance events for playback.
[Restore](library.md) only if the version should become the editing base.
