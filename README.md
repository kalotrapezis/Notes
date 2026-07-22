# Notes

A GTK4 / libadwaita notes app for Debian-based Linux that is also the sync
server for the [Simple Notes Sync](https://github.com/inventory69/simple-notes-sync)
Android app.

Notes began as an independent, more polished native Linux desktop counterpart
to Simple Notes Sync. It is a port rather than a wrapper: it reads and writes
the same on-disk format, but provides its own desktop interface. Unlike the
upstream server setup, Notes embeds WebDAV and acts as both the application and
the server, so the phone talks directly to your desktop — no Docker container,
no second machine and no separately managed server.

<p align="center">
  <img src="docs/screenshots/showcase-overview.png" alt="Notes for Linux showing fictional colour-coded notes, folders, tags and a checklist" width="100%">
</p>

## Highlights

- Native GTK4 / libadwaita interface with colour-coded note cards.
- Text notes and interactive checklists with Markdown formatting tools.
- Folders, tags, pinning, archive, recoverable trash and bulk editing.
- Fast search across the whole vault.
- Google Keep and Obsidian / Markdown import with explicit organisation modes.
- Whole-vault backup and validated restore with an automatic safety snapshot.
- Embedded WebDAV server for direct Android sync.
- Keyboard-first workflow for creating, finding, organising and archiving notes.

<p align="center">
  <img src="docs/screenshots/showcase-search.png" alt="Global note search using fictional demo content" width="100%">
</p>

<p align="center">
  <img src="docs/screenshots/showcase-backup.png" alt="Import, backup, restore and sync menu shown with fictional demo notes" width="100%">
</p>

<sub>All screenshots use an isolated vault containing fictional demo notes; no personal data is shown.</sub>

## How it relates to upstream

| Upstream (Android) | Here (Linux) |
|---|---|
| Kotlin + Jetpack Compose | Rust + GTK4 / libadwaita |
| `server/` = `hacdias/webdav` in Docker | WebDAV server embedded in the app |
| `/notes/<uuid>.json` master | identical |
| `/notes-md/<Title>.md` mirror | identical (YAML frontmatter: `id`, `created`, `updated`, `tags`) |
| Folders → subdirectories | identical |
| Last-write-wins on `updated` | identical |

Unknown JSON fields written by a newer Android build are preserved on
round-trip, so editing a note on the desktop never silently drops data.

## Data layout

```
~/.local/share/Notes/
  notes/            <uuid>.json        master
  notes/<Folder>/   <uuid>.json        notes in a folder
  notes-md/         <Title>.md         mirror for external editors
```

## Build

### Install the Debian package

Download `notes_0.0.1-1_amd64.deb` from the
[v0.0.1 release](https://github.com/kalotrapezis/Notes/releases/tag/v0.0.1), then run:

```bash
sudo apt install ./notes_0.0.1-1_amd64.deb
```

### Build from source

Debian / Ubuntu build dependencies:

```bash
sudo apt install build-essential pkg-config libgtk-4-dev libadwaita-1-dev
cargo build --release
```

Run:

```bash
cargo run --release
```

## Package as a .deb

```bash
cargo install cargo-deb
cargo deb
sudo apt install ./target/debian/notes_0.0.1-1_amd64.deb
```

## Connecting the Android app

1. **⋮ → Server & Sync…**, set a password, choose **All interfaces** so the
   phone can reach this machine, and switch the server on.
2. The dialog lists the URLs to use, e.g. `http://192.168.1.100:8080/`.
3. In the Android app: **Settings → Server**, enter that URL plus the username
   and password, and sync.

The server binds to `127.0.0.1` by default; LAN exposure is opt-in. Credentials
live in `~/.config/Notes/config.json`, which is written `0600` —
the password is stored in plaintext there, so treat it like any other dotfile
secret.

## Status

Working: text and checklist editing, Markdown formatting, folders, tags,
colour coding, pinning, archive, recoverable trash and permanent delete, bulk
editing, global search, Google Keep and Obsidian import, backup and restore,
Markdown mirror, keyboard shortcuts, preferences, and the embedded WebDAV
server with Basic auth.

Not yet ported from upstream: attachment / image sync.

## Licence

AGPL-3.0-or-later, matching upstream.
