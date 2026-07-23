# Notes 0.0.2 release checks

Use an isolated library where practical. Notes stores its configuration in
`~/.config/Notes/config.json` and its default library in
`~/.local/share/Notes/`.

## Core editing

- Create, edit, reopen and delete a text note.
- Confirm title and body autosave and Undo/Redo work.
- Add/remove tags, change colour, pin, archive, restore and move to Trash.
- Search title, body, tags and checklist items, including Greek text.
- Sort the list by each field in both directions.

## Live Preview

- Enter headings, bold, italic and strikethrough Markdown.
- Toggle Live Preview beside Pin and confirm syntax markers disappear.
- Edit directly in Live Preview.
- Apply `Ctrl+B`, `Ctrl+I`, `Ctrl+S` and `Ctrl+1`/`2`/`3` to selections.
- Toggle back and confirm the stored source remains Markdown.

## Checklists

- Create a checklist and enter several items rapidly with Enter.
- Confirm every item remains visible and no blank row spacing appears.
- Check and uncheck items around the completed divider.
- Test every checklist sort option.
- Reopen the note and confirm text, checks and ordering persisted.

## Settings and sync

- Open Settings with `Ctrl+,` and inspect Automatic, Server and Storage.
- Start the WebDAV server and sync once from the Android app.
- Save a network profile, apply it, and reopen Settings to confirm persistence.
- Enable **Keep running in background**, close the window and verify phone sync
  continues.
- Launch Notes again and confirm the same instance is raised.
- Open **About Notes** and confirm the exact release version is `0.0.2`.

## Storage safety

- Open the tag-to-folder converter and review the dry-run summary.
- Confirm an already-foldered tagged note is excluded from the move count.
- Convert an isolated library and verify a pre-conversion backup ZIP is created.
- Import the same Keep or Markdown source twice and confirm the second import
  updates rather than duplicates notes.
- Export and restore a portable backup.

## Known limitations

- Image/attachment sync is not implemented.
- Checklist drag-to-reorder is not implemented.
- Live Preview applies to text notes, not checklist notes.
