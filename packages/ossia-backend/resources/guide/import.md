# Import and transcription

For score creation and editing, see [Create and edit](editing.md). For verification, see [Evidence and checks](evidence.md).

## Import a score

For `.ossia` files, follow [Ossia packages](#ossia-packages-ossia) below.
For formats that return a background job, follow these steps.

1. Use `ossia_import` directly unless you need to inspect, compare or repair
   candidates first. Import summaries omit source, so use `ossia_convert` for
   that work. See [Operations](operations.md) for job handling.
2. Set `expect` or `reference` only when the task establishes the expected result.
3. Review the report and verification. `needs-confirmation` creates no document.
   Review losses and `playbackError`, explain unavailable playback, and obtain
   the user's choice. To proceed, retry with the report's `confirmation` value
   and the same input, service and options. A refused input cannot be forced.
   If an expectation or reference fails, no document is created. The job
   error includes `verification.differences` and actual pitches.
4. When a document is created, inspect the rendered score as needed. Call
   `ossia_context` for its score link and include the link in the reply. For
   image and PDF transcription, see the workflow below.

## Import inputs

### Ossia packages (`.ossia`)

Use `ossia_import` directly. A `score-package` result has no job to poll.
A matching library score opens immediately. For `needs-confirmation`, ask
whether the user trusts the file to run its embedded LilyPond code. Only
after approval, retry the same path with the returned `confirmation`.
If the file changes, inspect it again and renew approval.

Use the returned `documentId` with `ossia_context` and share the score link.
A successful import may leave an editable draft if compilation failed.

### LilyPond (`.ly`)

Import the original file directly. Top-level `\version` declarations must
agree and fall between 2.14.0 and the bundled version. A missing patch number
means zero. Ossia preserves the original file alongside the migrated score.

### MusicXML (`.musicxml`, `.xml`, `.mxl`)

Try the alternate converter when notation is unsupported or a comparison
would help resolve a discrepancy.

For unpitched parts, follow each note's instrument reference and check its sound
against the source. Compare staff position and notehead separately. Flag
ambiguous mappings, including unpitched notes with only a display position.
A clef alone cannot identify the instrument.

### MIDI (`.mid`, `.midi`)

Ossia notation is the default for MIDI, including MIDI produced by audio
transcription. Check the report for the timing source. The MIDI grid does
not infer pickups. `modelsUsed` lists models in pipeline order, including
cached results and models run before fallback. An empty list means none.
An absent list means unknown.

Part selection and timing overrides require the Ossia engine. If the user
requests another engine, check its availability and supported options first.

#### Select parts for notation

Before filtering, page through `ossia_midi_notes` with `nextOffset`. Match
attacks by track, channel, program and family. A track may contain several
instruments. For unpitched notes, check the sound ID and name. A generic
label such as `Percussion 82` identifies only a key.

Channel 9 matches the `percussion` family, never a melodic program.

Check first entrances against the original bar grid and verify written
transposition separately from playback. Report missing parts, unmapped sounds,
sample substitutions and timing conflicts. A program assigned during audio
transcription may represent a whole instrument family.

### Audio (`.wav`)

Call `ossia_model_services` and compare each ready `audio_transcription`
service's `purpose` and `capabilities` with the recording, target parts and
requested options. Honor the user's choice. Check the selected service's
limitations and licensing.

If no service qualifies, explain what is missing and direct the user to
**Model services → Audio transcription**. MCP and CLI cannot change settings.
Notify the user before sending audio to a remote service. Wait for one job
to finish before trying another.

If isolating a part would help with transcription or verification, use a
ready `audio_separation` service. Audition the stems before choosing which
ones to transcribe.

For part extraction, verify that the service supports multi-instrument
transcription and part selection. Select the requested parts after transcription.
Only specify instrumentation when the full ensemble is known.
If the cached result has been cleaned up, transcribe again.

If the report provides MIDI in `audioSource`, inspect it as above. Report any
count of omitted notes. Check the meter, rhythm, voices and playback against
the recording. Uniform velocities cannot establish accents. If you cannot
analyze the audio, say so.

### Image and PDF (`.pdf`, `.png`, `.jpg`, `.jpeg`, `.tif`, `.tiff`)

Call `ossia_model_services` (CLI: `ossia model-services`) to find a ready
local `score_transcription` model. Honor the user's choice or restrictions, and read
each selected model's limitations and licensing before using it.

If image quality may be causing errors, use `ossia_utils` (CLI: `ossia utils`)
to resize an image, enhance it with a ready `image_enhancement` model, or render
a PDF page to an image. Retry using the copy and compare with the original.

Compare the candidate with the original image or PDF, including notes, rhythm,
voices and markings. If the result is unusable or materially inaccurate, try
other enabled, ready services that support the input, unless the user restricted
the service choice. Compare candidates before importing the best one.

If a service fails, report the failure and remedy; do not silently switch.
Respect the user's choice when trying other eligible models.

If the input returns `omr-not-configured`, inspect the image or render the PDF
pages as images with available tools, transcribe the music into a self-contained
LilyPond file, and follow [Create and edit](editing.md). Compare the rendered
result with the input and report uncertain details. If tools cannot inspect the
input, explain the limitation and request a usable source.

To download or enable a model, direct the user to **Model services → Score
transcription**. MCP and CLI cannot change settings. Do not edit
`preferences.json` directly.

### Proofread a score image or PDF

Align the original with the imported score by part, pickup, meter and key
changes, repeats and page transitions. Check for missing or duplicated bars
before relying on measure numbers. Reflow can move a passage to another page.

Use [music evidence](evidence.md) to check notes, rhythms and voices against
the original. Compare [rendered passages](output.md) with the original for
lyrics, fingerings, dynamics and other marks. Correct errors through the
[editing workflow](editing.md) and recheck affected passages, including
later entrances if timing changed. For bar-by-bar requests, cover every
measure in scope. Report any sampling, unreadable passages and remaining errors.

## Import reports and validation

`noteEvents` counts written note tokens, not performed MIDI notes.

Review the loss report and rendered score for notation, spacing and collisions.
Successful conversion, compilation or MIDI checks do not establish accuracy or
readability; compare against the source when possible.
