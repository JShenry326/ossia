# Operations

## Background jobs

Resubmit interrupted work. Poll `ossia_job` until `job.state` is terminal.
Progress alone cannot establish completion.

Interpret `completed` and `total` within the current phase. Units vary by
service and operation. Avoid percentages when counts are missing and do not
estimate remaining time. Report phase, elapsed time and cache reuse when
relevant. `audioTranscriptionReused` means a validated cached MIDI was reused.

## Update notices

The desktop performs update checks using its configured source and channel; the
backend does not check for updates.

If asked about updates, report the actual state and check time, including when
it is stale or unknown.

Dependency updates use local installation state, not an upstream network check.
