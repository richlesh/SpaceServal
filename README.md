# SpaceServal

A cross-platform desktop application built in Rust with [Slint](https://slint.dev/).

SpaceServal is a disk-usage visualizer, built on the Glowing Cat Software app
template: it ships the shared chrome and dialogs (About, startup Splash /
donation nag, License Key, and Settings) along with the licensing, theming, and
packaging machinery. The main window lists mounted volumes and opens a
per-volume explorer that charts where space is used.

## Features

- **Mounted volumes list** — every mounted drive / mount point with its label,
  file system, capacity, and a usage bar. Removable drives are always shown;
  network shares (SMB/NFS/AFP/…) appear when "Show Network Shares" is enabled.
  On macOS, removable volumes that `sysinfo` misses are recovered via
  `getfsstat`, and the firmlinked `/System/Volumes/Data` duplicate of `/` is
  hidden to match Finder.
- **Disk-usage explorer** — double-click a volume to open a window with a pie
  chart of the current directory's top-level contents. Each wedge / legend row
  shows the entry's name and size on disk; the current path and an **Up** button
  sit at the bottom. Double-click a directory wedge (or its legend row) to drill
  in.
  - **Streaming**: items appear as each size is computed, with an animated
    "Working…" indicator while a scan runs.
  - **Parallel**: subdirectory sizes are computed across a bounded worker pool.
  - **Cached**: completed scans are reused, so Up / revisits are instant.
  - **Hover** a wedge to see the entry's basename.
- **Find Duplicates** — the toolbar button in the explorer searches the current
  folder (or whole volume) for identical files, even when names and dates
  differ. Only files of equal size are read; a cheap head/tail hash narrows
  candidates and a full [BLAKE3](https://github.com/BLAKE3-team/BLAKE3) hash
  confirms (BLAKE3 is a strong 256-bit hash several times faster than SHA-256).
  Checksums are cached in a SQLite database keyed by path + size + modified time
  (`~/.config/glowingcat/spaceserval-hashes.sqlite`), so later searches skip
  unchanged files. Results are grouped by set with wasted space; hardlinks to one
  inode are not counted as waste, symlinks are ignored, unreadable files are
  skipped and reported, and a search can be cancelled. Files are only ever moved
  to the Trash / Recycle Bin, and at least one copy of every set is always kept.
- **File actions** — select one or more rows (click, Shift, Ctrl/Cmd) to
  **Open** them, see **What is this File** (an offline explanation with a safety
  hint and an online lookup link), or **Delete Immediately** after a
  confirmation list. Delete is permanent; use Find Duplicates for Trash-based
  cleanup.
- **Theming** that follows the OS light/dark setting and accent color, with a
  selectable font size.

## Workspace layout

```
SpaceServal/
├── Cargo.toml            # workspace (members: core, gui, launch)
├── Cross.toml            # aarch64 Linux cross-build config
├── .cargo/config.toml    # static CRT on Windows
├── core/                 # UI-free logic: duplicate finder + checksum cache (tests in core/tests)
├── gui/                  # the Slint desktop app
│   ├── build.rs          # compiles ui/app.slint; Windows icon/version resource
│   ├── app_icon.rc       # Windows icon resource script
│   ├── ui/app.slint      # Theme, dialogs (About/Splash/License/Settings), window
│   ├── ui/volume.slint   # Disk-usage explorer window (pie chart + legend)
│   └── src/
│       ├── main.rs
│       ├── app.rs         # controller: wires dialogs, theme, fonts, splash
│       ├── mounts.rs      # enumerate drives / mount points + network shares
│       ├── scan.rs        # directory scanner + pie-wedge geometry
│       ├── dupes.rs       # Find Duplicates window controller (ui/dupes.slint)
│       ├── menu_macos.rs  # native macOS menu bar (muda)
│       ├── license.rs     # HMAC salt (git-ignored secret)
│       ├── license_mgr.rs # license validation + persisted Settings
│       ├── sys_colors.rs  # cross-platform OS accent/font-size reader
│       ├── macos_theme.rs / win_theme.rs / linux_theme.rs
│       └── resources/     # app_icon.png / .ico / .icns / _256.png
├── launch/               # macOS launcher shim (Open-With forwarding)
├── packaging/            # .desktop file, Windows installer (Inno Setup)
└── .github/workflows/    # CI + multi-platform signed Release
```

## Building

```bash
cargo build --workspace
cargo run -p spaceserval-gui
```

### Linux build dependencies

```bash
sudo apt-get install -y build-essential libfontconfig-dev \
  libx11-dev libxcursor-dev libxrandr-dev libxi-dev \
  libgl1-mesa-dev libxkbcommon-dev
```

## Testing

```bash
cargo test --workspace
```

## Licensing

License keys are derived from the user's email with an HMAC:

```
key = HMAC-SHA256(LICENSE_SALT, email.lowercase().trim())
        -> hex, first 16 chars, uppercased, grouped XXXX-XXXX-XXXX-XXXX
```

The salt lives in `gui/src/license.rs`, which is **git-ignored** (a secret).
On a fresh clone / in CI, `gui/build.rs` regenerates it from the `LICENSE_SALT`
environment variable (or a placeholder, so the crate still compiles).

Generate a key locally with:

```bash
./generate_license_key.py user@example.com
```

Settings (including the saved license, theme, font size, and the
"Show Network Shares" toggle — removable drives are always listed) persist to
`~/.config/glowingcat/spaceserval-settings.json`.

## Packaging

- **macOS**: GlowingCatRustKit's `packaging/macos_bundle.sh <target> <out-dir>`
  (run from this repository's root) builds a signed `.app` + `.dmg` from
  `[package.metadata.glowingcat]` in `gui/Cargo.toml`.
- **Windows**: `packaging/windows/spaceserval.iss` (Inno Setup) builds an
  installer.
- **Linux**: `cargo deb` / `cargo generate-rpm` using the metadata in
  `gui/Cargo.toml`.

The GitHub `Release` workflow (GlowingCatRustKit's shared release workflow)
builds, signs, and publishes all of the above. Run it with a version, or tick
"Dry run" to build and package without committing, tagging or publishing.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
