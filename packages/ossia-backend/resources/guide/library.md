# History and deletion

## Choose the score state

Check `ossia_context` when the user means the current score. A draft may
differ from the saved head. For unsaved changes, use a check job matching
the workspace source hash. After a write, inspect the new check job.

Use `ossia_history` to [inspect or compare a saved version](evidence.md)
or [export it](output.md) directly. Restore only to make it the editing
base, then wait for restoration to finish before editing.

## Trash

Only force a move to trash if the user accepts cancelling jobs and ending
active edits. Resolve conflicts before retrying. Restoring a trashed score
does not reactivate its edit.
