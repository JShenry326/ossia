# Rendering and output

For version history, see [History and deletion](library.md). For musical evidence,
see [Evidence and checks](evidence.md). For job polling, see [Operations](operations.md).

## Source locations

Locations use UTF-8 byte spans, one-based pages/measures, zero-based staves and
SVG user units.

## Inspect a passage

Use `ossia_layout` on the relevant import or check job to locate the passage.
Match printed numbers to source measures before cropping. A pickup may count
as the first source measure. Check the visible staves in each system because
empty staves can disappear.

Use `ossia_output` to crop the corresponding measures as PNG or SVG from
the same score state. A staff crop may include nearby notation. Include
neighboring measures for ties, slurs and hairpins that cross the boundary.
If measure mapping is incomplete, read the page reason and inspect the
system or page instead. Use full pages to check breaks and overall spacing.

A range crossing pages merges matches on each page. Crops clip freehand
drawings to the selected area. Read the source and docs for clefs, keys and
time signatures.

## Output files

Inspect the returned files. Generating missing formats requires the same
engine build as the snapshot. Recheck the source if the build has changed.
Rendering hides LilyPond's default tagline. An explicit `tagline` keeps its value.

Unless the user specifies otherwise, export the whole score, include saved
drawings in PDF, PNG and SVG, and use PNG quality 90. Deliver multi-page
PNG or SVG exports as a single ZIP by default.

### Ossia packages

Use an Ossia package to share editable source, including a draft that fails to
compile. Export captures the source at submission without saving a version.
A job exports the checked source with the score title and instruments only.
To include annotations, drawings or history, choose a draft or a saved version.

History ends at the selected version. A draft includes the full saved history
when requested. Each included version carries its own selected annotations
and drawings. History can expose earlier edits, author names and summaries.
The original imported file and practice settings stay in the source library.

### MusicXML

Omit unpaired slur endpoints unless the user requests strict conversion.
Report any omissions listed in `diagnostics`.

Receiving editors reflow the score. Check lyrics, chord symbols, tablature
and cross-staff voices after interchange. Unsupported notation can block
export, including multiple movements, after-grace notes and voices moving
between separate parts.

For unpitched parts, verify sounds and rhythms as well as noteheads, stems and
display positions. MusicXML `midi-unpitched` counts from one, so a kick on MIDI
key 36 has value 37. Check the mapping in the receiving editor when possible.

### MIDI

MIDI preserves channel, controller, program, SysEx, tempo and time-signature events.
Check the exported programs against the intended instruments. A part may
receive a different channel after extraction. Verify percussion keys and
onsets on General MIDI channel 10 separately from pitched notes.

### WAV

The release tail may extend beyond the range end.
Check each part’s playback sound. Piano is built in. If an assigned sound is
unavailable, tell the user which sounds to enable or download in **Library →
Sounds** in the desktop window. Keep their part assignments unless they request a
change. MIDI export works without downloaded sounds.
Listen for the balance between parts and the decay of the final notes.
State whether the audio was actually heard.

### Audio range

Range exports include notes already sounding at the start. Notes extending
past the end are clipped.
SMPTE timing, format-2 MIDI and unreliable time signatures prevent range
export.
