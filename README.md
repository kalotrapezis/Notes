# Notes

A GTK4 / libadwaita notes app for Debian-based Linux that is also the sync
server for the [Simple Notes Sync](https://github.com/inventory69/simple-notes-sync)
Android app (an independent upstream project, linked for attribution).

This is a port, not a wrapper. It reads and writes the same on-disk format the
Android app syncs, and it embeds a WebDAV server so the phone talks to your
desktop directly — no Docker container, no second machine.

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
sudo dpkg -i target/debian/notes_0.1.0-1_amd64.deb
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

## Syncing to another server (client mode)

Settings → **Server** → *Sync to another server*: point this machine at a WebDAV
vault hosted elsewhere (another PC running Notes, a NAS, a hosted DAV account).
It uses the same rules the phone does — files over WebDAV, last-write-wins on
`updatedAt`, shared `notes/deletions.json` — so a PC behaves like a second phone.
Sync runs at launch, on the interval you pick, and on demand.

## Status

Working: notes list, folders, pinning, archive, trash and permanent delete,
Markdown mirror, embedded WebDAV server with Basic auth, preferences.

Not yet ported from upstream: the checklist editor (checklist notes are read
and mirrored correctly but edit as plain text), colour coding, note search,
Google Keep import, and asset/image sync.

## Licence

AGPL-3.0-or-later, matching upstream.
