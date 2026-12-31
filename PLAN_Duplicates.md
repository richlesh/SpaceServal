# PLAN: Find Duplicates (SpaceServal 1.3.0)

## Goal / exact requirements
Add a 'find duplicates' feature that finds duplicate files on a volume or directory even if dates differ.
- Only checksum files with the same size (group by size first; optionally partial-hash prefilter then full hash; fast strong hash such as blake3 or sha256, justify).
- Persist checksums with file path, modified date and size in a local cache DB (SQLite via rusqlite or simple on-disk format; location per OS config dir) so future searches skip re-hashing unchanged files (match on path+size+mtime).
- GUI (Slint): results grouped by duplicate set with sizes and wasted space, select/open/reveal, safe actions (move to trash, never auto-delete; keep-one helpers).
- Handle symlinks/hardlinks (hardlinks to same inode are NOT wasted space), permission errors, cancellation, progress.
- Core-level test with generated temp files.
- Bump version 1.2.1 -> 1.3.0. Branch `1.3.0`, worktree `ss-130`.
- The main checkout has an uncommitted user edit to gui/src/app.rs: leave it alone (keep my app.rs edits small and away from `run()` ~line 146 to avoid merge conflicts).

## Current state of repo
- Rust workspace, members `gui` (Slint 1.18 desktop app) and `launch` (macOS shim). Version 1.2.1 in `[workspace.package]` (Cargo.toml), UserGuide text.md ("**Version 1.2.1**"), Cargo.lock.
- There is NO `cli`/`core` crate. Logic lives in gui/src (scan.rs, mounts.rs, ...). UI in gui/ui/app.slint + volume.slint (per-volume explorer window).
- Existing delete is permanent (`parallel_delete` in app.rs). Settings in `~/.config/glowingcat/` via glowingcat-rust-kit; `dirs` crate available.
- Build: `cargo build`, tests `cargo test`. Deps via git (GlowingCatRustKit 2.6.0).

## Design decisions
- New workspace crate `core/` (`spaceserval-core`, lib, no GUI deps) holding `duplicates` (finder) and `hashcache` (SQLite). gui depends on it. Gives the requested core-level test and keeps the finder UI-free.
- Hash: blake3 (much faster than sha256, 256-bit strong, multithreading not needed; pure-Rust fallback builds everywhere). Alternative sha256: slower, no benefit for dedupe. Collisions negligible.
- Pipeline: walk (no symlink follow, skip non-regular files, dedupe by (dev,inode) so hardlinks count once as one "file" with multiple paths) -> group by size (skip size 0, min size option) -> partial hash (first 64 KiB... blake3 of head+tail) -> full hash for partial collisions -> group by full hash. Cache holds full hashes (and partial) keyed path+size+mtime(ns).
- Hardlinks: files sharing (dev,inode) form one physical copy; wasted = (physical copies - 1) * size. Hardlink paths displayed but flagged.
- Symlinks: never followed, never hashed or reported.
- Cache: rusqlite (bundled) at `<dirs::config_dir or ~/.config>/glowingcat/spaceserval-hashes.sqlite`. Alternative: flat file; SQLite chosen for concurrent safe upserts and pruning. Cache failures degrade to no-cache, never fail the search.
- Cancel: AtomicBool checked in walk and per 1 MiB chunk. Progress: callback with phase, files seen, bytes hashed.
- Errors: permission/IO errors collected in `skipped` list, scan continues.
- Trash: `trash` crate (macOS/Win/Linux); never permanent delete. Keep-one helpers: keep newest/oldest/shortest path/first; refuse to select every member of a set.
- Open/reveal: reuse app.rs `os_open_path`; reveal via `open -R` / explorer /select / xdg-open parent.
- GUI: new `DuplicatesWindow` in gui/ui/dupes.slint, opened from a toolbar button in the volume window for the current directory (and the volume root). Logic in gui/src/dupes.rs.

## Tasks
- [x] 1 Commit PLAN
- [x] 2 core crate: hash cache (SQLite)
- [x] 3 core crate: duplicate finder (size->partial->full, hardlinks, symlinks, cancel, progress)
- [x] 4 core tests with generated temp files (dups with different mtimes, hardlink, symlink, unreadable file, cancel, cache reuse)
- [x] 5 GUI window (Slint) + gui/src/dupes.rs wiring, trash action, keep-one helpers, open/reveal
- [x] 6 README + UserGuide sections
- [x] 7 Version bump 1.3.0 (own commit)
- [x] 8 cargo build / test / clippy; update PLAN; copy back; remove worktree

## Verification
`cargo test -p spaceserval-core`, `cargo build` (whole workspace), `cargo test`. GUI is compiled but not launched/interactively tested.

## Risks
- Slint UI compile errors; trash/rusqlite bundled adds build time and C compile (cc available on mac).
- app.rs merge conflict with user's uncommitted edit (kept to a few lines elsewhere).
- Windows/Linux paths untested on this Mac.

## Restart notes
- Worktree: `$KIROCREW_SCRATCH/ss-130` (/Users/rich/.kiro/crew/scratch/8c91e018/ss-130), branch `1.3.0` from `main`.
- Build: `cargo build`; test: `cargo test -p spaceserval-core`.
- This file is mirrored in the main checkout (untracked) and committed in the branch.

## Outcome (final)
- All tasks done. `cargo build --workspace`, `cargo clippy --workspace --all-targets` (0 warnings), `cargo test --workspace` (6 core integration tests, 40 gui unit tests incl. keep-one helpers) pass on macOS arm64.
- Not run: the GUI itself (not launched), Trash action against real files, Windows/Linux builds, hardlinks on Windows (not detected; documented shortcut).
- Decisions to review: new `core/` crate (repo had no core/cli); `trash` crate; SQLite via rusqlite (bundled C build); cache path `~/.config/glowingcat/spaceserval-hashes.sqlite`; same-filesystem only; hashing single-threaded.
- gui/src/app.rs: only added `on_find_duplicates` handler and `pub(crate)` on `os_open_path` (will merge cleanly with the user's uncommitted edit near `run()`, but check).
