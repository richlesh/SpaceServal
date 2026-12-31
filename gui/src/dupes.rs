//! Controller for the Find Duplicates window.
//!
//! The search runs on a worker thread ([`spaceserval_core::duplicates`]); this
//! module owns the results, the "marked for Trash" flags and the safety rules:
//! nothing is ever deleted permanently, and every set keeps at least one copy.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use spaceserval_core::cache::{self, HashCache};
use spaceserval_core::duplicates::{self, DuplicateSet, Options, Phase, Progress, Report};

use crate::app::{DupRow, DuplicatesWindow, VolumeWindow};
use crate::mounts::format_bytes;

thread_local! {
    /// Open windows, kept alive while shown.
    static OPEN: RefCell<Vec<DuplicatesWindow>> = const { RefCell::new(Vec::new()) };
}

/// Result of a background Trash run.
struct TrashOutcome {
    moved: Vec<PathBuf>,
    failed: Vec<(PathBuf, String)>,
}

#[derive(Default)]
struct State {
    folder: PathBuf,
    sets: Vec<DuplicateSet>,
    /// `checked[set][copy]`: marked for the Trash.
    checked: Vec<Vec<bool>>,
    /// Row index -> (set, copy); `None` for header rows.
    index: Vec<Option<(usize, usize)>>,
    /// Note from the last search (skipped files etc.), shown in the status.
    search_note: String,
    cancel: Arc<AtomicBool>,
    progress: Arc<Mutex<Option<Progress>>>,
    report: Arc<Mutex<Option<Report>>>,
    trash: Arc<Mutex<Option<TrashOutcome>>>,
}

/// Open a Find Duplicates window for `folder`, styled like `parent`, and start
/// searching immediately.
pub fn open(parent: &VolumeWindow, folder: PathBuf) {
    let win = match DuplicatesWindow::new() {
        Ok(w) => w,
        Err(e) => {
            tracing::error!("cannot create duplicates window: {e}");
            return;
        }
    };
    win.set_theme_dark(parent.get_theme_dark());
    win.set_base_font_size(parent.get_base_font_size());
    win.set_window_icon(parent.get_window_icon());
    win.set_folder(SharedString::from(folder.display().to_string()));

    let state = Rc::new(RefCell::new(State {
        folder,
        ..State::default()
    }));
    wire(&win, &state);
    start(&win, &state);
    let _ = win.show();
    OPEN.with(|o| o.borrow_mut().push(win));
}

fn wire(win: &DuplicatesWindow, state: &Rc<RefCell<State>>) {
    win.on_start({
        let (h, s) = (win.as_weak(), state.clone());
        move || {
            if let Some(w) = h.upgrade() {
                start(&w, &s);
            }
        }
    });
    win.on_cancel({
        let s = state.clone();
        move || s.borrow().cancel.store(true, Ordering::Relaxed)
    });
    win.on_poll({
        let (h, s) = (win.as_weak(), state.clone());
        move || {
            if let Some(w) = h.upgrade() {
                poll(&w, &s);
            }
        }
    });
    win.on_toggle({
        let (h, s) = (win.as_weak(), state.clone());
        move |i| {
            if let Some(w) = h.upgrade() {
                toggle(&w, &s, i as usize);
            }
        }
    });
    win.on_open_row({
        let s = state.clone();
        move |i| {
            if let Some(p) = row_path(&s.borrow(), i as usize) {
                let _ = crate::app::os_open_path(&p);
            }
        }
    });
    win.on_reveal_row({
        let s = state.clone();
        move |i| {
            if let Some(p) = row_path(&s.borrow(), i as usize) {
                let _ = reveal(&p);
            }
        }
    });
    let keep = |kind: Keep| {
        let (h, s) = (win.as_weak(), state.clone());
        move || {
            if let Some(w) = h.upgrade() {
                keep_one(&s, kind);
                refresh(&w, &s);
            }
        }
    };
    win.on_keep_newest(keep(Keep::Newest));
    win.on_keep_oldest(keep(Keep::Oldest));
    win.on_keep_shortest(keep(Keep::Shortest));
    win.on_clear_marks({
        let (h, s) = (win.as_weak(), state.clone());
        move || {
            if let Some(w) = h.upgrade() {
                for v in s.borrow_mut().checked.iter_mut() {
                    v.iter_mut().for_each(|c| *c = false);
                }
                refresh(&w, &s);
            }
        }
    });
    win.on_trash_marked({
        let (h, s) = (win.as_weak(), state.clone());
        move || {
            if let Some(w) = h.upgrade() {
                let list = marked_paths(&s.borrow());
                if list.is_empty() || !safe_to_trash(&s.borrow()) {
                    return;
                }
                let text = list
                    .iter()
                    .map(|p| format!("• {}", p.display()))
                    .collect::<Vec<_>>()
                    .join("\n");
                w.set_dialog_text(SharedString::from(text));
                w.set_dialog(1);
            }
        }
    });
    win.on_confirm_trash({
        let (h, s) = (win.as_weak(), state.clone());
        move || {
            if let Some(w) = h.upgrade() {
                confirm_trash(&w, &s);
            }
        }
    });
    win.on_trash_done({
        let (h, s) = (win.as_weak(), state.clone());
        move || {
            if let Some(w) = h.upgrade() {
                trash_done(&w, &s);
            }
        }
    });
}

fn start(win: &DuplicatesWindow, state: &Rc<RefCell<State>>) {
    if win.get_running() {
        return;
    }
    let (folder, cancel, progress, report) = {
        let mut s = state.borrow_mut();
        s.sets.clear();
        s.checked.clear();
        s.cancel = Arc::new(AtomicBool::new(false));
        *s.progress.lock().unwrap() = None;
        *s.report.lock().unwrap() = None;
        (
            s.folder.clone(),
            s.cancel.clone(),
            s.progress.clone(),
            s.report.clone(),
        )
    };
    refresh(win, state);
    win.set_running(true);
    win.set_progress(-1.0);
    win.set_status(SharedString::from("Scanning folders…"));

    let weak = win.as_weak();
    std::thread::spawn(move || {
        // A missing or broken cache only costs speed.
        let mut cache = cache::default_path().and_then(|p| match HashCache::open(&p) {
            Ok(c) => Some(c),
            Err(e) => {
                tracing::warn!("hash cache unavailable: {e}");
                None
            }
        });
        let rep = duplicates::find_duplicates(
            &folder,
            &Options::default(),
            cache.as_mut(),
            &cancel,
            &mut |p| *progress.lock().unwrap() = Some(p.clone()),
        );
        drop(cache);
        *report.lock().unwrap() = Some(rep);
        let _ = weak.upgrade_in_event_loop(|w| w.invoke_poll());
    });
}

/// Timer / completion hook: take a finished report, or show progress.
fn poll(win: &DuplicatesWindow, state: &Rc<RefCell<State>>) {
    let done = state.borrow().report.lock().unwrap().take();
    if let Some(rep) = done {
        let mut s = state.borrow_mut();
        s.search_note = if rep.cancelled {
            "Search cancelled.".to_string()
        } else {
            let mut n = format!(
                "Scanned {} files; read {} from disk ({} from cache).",
                rep.files_scanned,
                format_bytes(rep.bytes_hashed),
                rep.cache_hits
            );
            if !rep.skipped.is_empty() {
                n.push_str(&format!(
                    " {} items could not be read (permissions?).",
                    rep.skipped.len()
                ));
            }
            n
        };
        s.checked = rep
            .sets
            .iter()
            .map(|d| vec![false; d.copies.len()])
            .collect();
        s.sets = rep.sets;
        drop(s);
        win.set_running(false);
        refresh(win, state);
        return;
    }
    let p = state.borrow().progress.lock().unwrap().clone();
    if let Some(p) = p {
        let cur = p
            .current
            .as_deref()
            .map(|c| c.display().to_string())
            .unwrap_or_default();
        let (text, frac) = match p.phase {
            Phase::Walking => (format!("Scanning folders… {} files", p.files_seen), -1.0),
            Phase::PartialHash | Phase::FullHash => {
                let f = if p.bytes_total > 0 {
                    p.bytes_done as f32 / p.bytes_total as f32
                } else {
                    -1.0
                };
                let what = if p.phase == Phase::PartialHash {
                    "Comparing file starts"
                } else {
                    "Checksumming"
                };
                (
                    format!(
                        "{what}… {} / {}   {cur}",
                        format_bytes(p.bytes_done),
                        format_bytes(p.bytes_total)
                    ),
                    f,
                )
            }
            Phase::Done => (String::new(), 1.0),
        };
        win.set_status(SharedString::from(text));
        win.set_progress(frac);
    }
}

fn toggle(win: &DuplicatesWindow, state: &Rc<RefCell<State>>, row: usize) {
    {
        let mut s = state.borrow_mut();
        let Some(Some((si, ci))) = s.index.get(row).copied() else {
            return;
        };
        let now = !s.checked[si][ci];
        // Never allow marking every copy of a set.
        if now && s.checked[si].iter().enumerate().all(|(i, c)| i == ci || *c) {
            drop(s);
            win.set_status(SharedString::from(
                "Keep at least one copy of each set: unmark another copy first.",
            ));
            return;
        }
        s.checked[si][ci] = now;
    }
    refresh(win, state);
}

#[derive(Clone, Copy)]
enum Keep {
    Newest,
    Oldest,
    Shortest,
}

/// Mark every copy except one per set (the keeper by `kind`).
fn keep_one(state: &Rc<RefCell<State>>, kind: Keep) {
    let mut s = state.borrow_mut();
    let State { sets, checked, .. } = &mut *s;
    for (set, marks) in sets.iter().zip(checked.iter_mut()) {
        let copies = &set.copies;
        let keeper = (0..copies.len())
            .min_by(|&a, &b| {
                let (ca, cb) = (&copies[a], &copies[b]);
                let by_path = ca.paths[0].cmp(&cb.paths[0]);
                match kind {
                    Keep::Newest => cb.modified.cmp(&ca.modified).then(by_path),
                    Keep::Oldest => ca.modified.cmp(&cb.modified).then(by_path),
                    Keep::Shortest => ca.paths[0]
                        .as_os_str()
                        .len()
                        .cmp(&cb.paths[0].as_os_str().len())
                        .then(by_path),
                }
            })
            .unwrap_or(0);
        for (i, m) in marks.iter_mut().enumerate() {
            *m = i != keeper;
        }
    }
}

fn marked_paths(s: &State) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for (set, marks) in s.sets.iter().zip(&s.checked) {
        for (c, m) in set.copies.iter().zip(marks) {
            if *m {
                out.extend(c.paths.iter().cloned());
            }
        }
    }
    out
}

/// True when every set still has an unmarked copy.
fn safe_to_trash(s: &State) -> bool {
    s.checked.iter().all(|m| m.iter().any(|c| !*c))
}

fn confirm_trash(win: &DuplicatesWindow, state: &Rc<RefCell<State>>) {
    let paths = {
        let s = state.borrow();
        if !safe_to_trash(&s) {
            return;
        }
        marked_paths(&s)
    };
    if paths.is_empty() {
        return;
    }
    win.set_running(true);
    win.set_progress(-1.0);
    win.set_status(SharedString::from("Moving to Trash…"));
    let slot = state.borrow().trash.clone();
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let (mut moved, mut failed) = (Vec::new(), Vec::new());
        for p in paths {
            match trash::delete(&p) {
                Ok(()) => moved.push(p),
                Err(e) => failed.push((p, e.to_string())),
            }
        }
        *slot.lock().unwrap() = Some(TrashOutcome { moved, failed });
        let _ = weak.upgrade_in_event_loop(|w| w.invoke_trash_done());
    });
}

fn trash_done(win: &DuplicatesWindow, state: &Rc<RefCell<State>>) {
    let Some(out) = state.borrow().trash.lock().unwrap().take() else {
        return;
    };
    let mut freed = 0u64;
    {
        let mut s = state.borrow_mut();
        for set in &mut s.sets {
            for c in &mut set.copies {
                let before = c.paths.len();
                c.paths.retain(|p| !out.moved.contains(p));
                if c.paths.is_empty() && before > 0 {
                    freed += set.size;
                }
            }
            set.copies.retain(|c| !c.paths.is_empty());
        }
        s.sets.retain(|d| d.copies.len() >= 2);
        s.checked = s.sets.iter().map(|d| vec![false; d.copies.len()]).collect();
    }
    win.set_running(false);
    refresh(win, state);
    let mut text = format!(
        "Moved {} files to the Trash, freeing {}.",
        out.moved.len(),
        format_bytes(freed)
    );
    if !out.failed.is_empty() {
        text.push_str("\n\nCould not move:\n");
        for (p, e) in &out.failed {
            text.push_str(&format!("• {}: {e}\n", p.display()));
        }
    }
    win.set_dialog_text(SharedString::from(text));
    win.set_dialog(2);
}

/// Rebuild the row model and summary from the state.
fn refresh(win: &DuplicatesWindow, state: &Rc<RefCell<State>>) {
    let mut s = state.borrow_mut();
    let mut rows = Vec::new();
    let mut index = Vec::new();
    let (mut wasted, mut marked_n, mut marked_bytes) = (0u64, 0i32, 0u64);
    for (si, set) in s.sets.iter().enumerate() {
        wasted += set.wasted_bytes();
        rows.push(DupRow {
            header: true,
            label: SharedString::from(format!(
                "{} copies × {}   wasted {}",
                set.copies.len(),
                format_bytes(set.size),
                format_bytes(set.wasted_bytes())
            )),
            detail: SharedString::new(),
            checked: false,
        });
        index.push(None);
        for (ci, c) in set.copies.iter().enumerate() {
            let mut detail = c.modified.map(fmt_time).unwrap_or_default();
            if c.paths.len() > 1 {
                detail.push_str(&format!("  +{} hardlink(s)", c.paths.len() - 1));
            }
            let checked = s.checked[si][ci];
            if checked {
                marked_n += 1;
                marked_bytes += set.size;
            }
            rows.push(DupRow {
                header: false,
                label: SharedString::from(c.paths[0].display().to_string()),
                detail: SharedString::from(detail),
                checked,
            });
            index.push(Some((si, ci)));
        }
    }
    let summary = if s.sets.is_empty() {
        String::new()
    } else {
        format!(
            "{} duplicate sets, {} wasted. Marked: {} files, {} to free.",
            s.sets.len(),
            format_bytes(wasted),
            marked_n,
            format_bytes(marked_bytes)
        )
    };
    s.index = index;
    let note = s.search_note.clone();
    drop(s);
    win.set_rows(ModelRc::new(VecModel::from(rows)));
    win.set_checked_count(marked_n);
    win.set_summary(SharedString::from(summary));
    if !win.get_running() {
        win.set_status(SharedString::from(note));
    }
}

fn row_path(s: &State, row: usize) -> Option<PathBuf> {
    let (si, ci) = s.index.get(row).copied().flatten()?;
    s.sets.get(si)?.copies.get(ci)?.paths.first().cloned()
}

fn fmt_time(t: std::time::SystemTime) -> String {
    chrono::DateTime::<chrono::Local>::from(t)
        .format("%Y-%m-%d %H:%M")
        .to_string()
}

/// Show `path` selected in the system file manager.
fn reveal(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg("-R")
            .arg(path)
            .spawn()
            .map(|_| ())
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .spawn()
            .map(|_| ())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        // No portable "select" on Linux: open the containing folder.
        std::process::Command::new("xdg-open")
            .arg(path.parent().unwrap_or(path))
            .spawn()
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use spaceserval_core::duplicates::Copy;
    use std::time::{Duration, UNIX_EPOCH};

    fn copy(path: &str, secs: u64) -> Copy {
        Copy {
            paths: vec![PathBuf::from(path)],
            modified: Some(UNIX_EPOCH + Duration::from_secs(secs)),
        }
    }

    fn state() -> Rc<RefCell<State>> {
        let set = DuplicateSet {
            size: 10,
            hash: String::new(),
            copies: vec![
                copy("/a/long/path/x", 200),
                copy("/b", 100),
                copy("/c/mid", 300),
            ],
        };
        Rc::new(RefCell::new(State {
            checked: vec![vec![false; 3]],
            sets: vec![set],
            ..State::default()
        }))
    }

    #[test]
    fn keep_helpers_leave_exactly_one_unmarked() {
        for (kind, keeper) in [(Keep::Newest, 2), (Keep::Oldest, 1), (Keep::Shortest, 1)] {
            let s = state();
            keep_one(&s, kind);
            let marks = s.borrow().checked[0].clone();
            let unmarked: Vec<_> = (0..3).filter(|&i| !marks[i]).collect();
            assert_eq!(unmarked, vec![keeper]);
            assert!(safe_to_trash(&s.borrow()));
        }
    }

    #[test]
    fn marking_every_copy_is_unsafe() {
        let s = state();
        s.borrow_mut().checked[0] = vec![true; 3];
        assert!(!safe_to_trash(&s.borrow()));
    }
}
