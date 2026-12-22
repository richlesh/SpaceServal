//! Native macOS menu bar (built with [`muda`]). The App, Edit and Help menus
//! come from GlowingCatRustKit; this file adds SpaceServal's File menu and
//! the disk-usage window's right-click menu, and routes the clicks.
//!
//! On macOS the menu bar lives in the system bar at the top of the screen, not
//! inside the window. Slint's declarative `MenuBar` *does* render natively via
//! muda, but in Slint 1.18 it always synthesises a fixed Application menu
//! (About / Services / Hide / Quit) and gives no way to inject our own
//! *About…* or *Settings…* items into it ("menu roles" are not implemented
//! yet). So on macOS we bypass the Slint `MenuBar` and build the whole menu
//! ourselves with muda, which lets us put *About SpaceServal…* and
//! *Settings…* in the Application menu exactly where macOS users expect them.
//!
//! The muda version is pinned in `Cargo.toml` to the same one Slint's winit
//! backend uses, so there is a single `muda` in the dependency tree and its
//! process-global `MenuEvent` channel is shared. Because our UI contains no
//! Slint `MenuBar`/`ContextMenuArea` on macOS, Slint never installs its own
//! muda event handler, leaving `MenuEvent::receiver()` free for us to poll.

use glowingcat_rust_kit::menu_macos::{self, Quit, StandardItem};
use muda::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use slint::ComponentHandle;

use crate::app::{MainWindow, VolumeWindow};

use std::cell::RefCell;

// ---- Volume-window right-click menu -------------------------------------
//
// A Slint `ContextMenuArea` renders natively through muda on macOS, and its
// activation events travel on muda's *process-global* `MenuEvent` channel —
// the very channel our app menu already owns via `set_event_handler` (muda
// allows only one handler; whoever sets it first wins). So Slint's own
// forwarder never installs and the volume window's context-menu clicks would
// be delivered to us and dropped. To keep the app's "all muda through our
// handler" design, the volume window asks us (via `request-context-menu`) to
// build and show the menu with muda ourselves, using ids we recognise and
// route back to the right window below.
//
// Item ids are `vol.<n>.<action>`, where `<n>` identifies the window in
// `VOLUME_WINDOWS`. The action operates on the window's current selection
// (the right-clicked row was already selected before the menu was shown).
const ID_VOL_PREFIX: &str = "vol.";

thread_local! {
    /// Live volume windows keyed by a small integer embedded in their menu
    /// item ids. Weak so closing a window lets it drop; stale entries are
    /// skipped on dispatch.
    static VOLUME_WINDOWS: RefCell<Vec<(u64, slint::Weak<VolumeWindow>)>> =
        const { RefCell::new(Vec::new()) };
    static NEXT_VOLUME_ID: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Register a volume window so its native right-click menu can be routed, and
/// wire its `request-context-menu` callback to show that menu. Call once per
/// window, after its action callbacks (`on_open_selection`, etc.) are set.
pub fn attach_volume_window(win: &VolumeWindow) {
    let id = NEXT_VOLUME_ID.with(|c| {
        let v = c.get();
        c.set(v + 1);
        v
    });
    VOLUME_WINDOWS.with(|m| {
        let mut m = m.borrow_mut();
        // Drop any windows that have since closed to keep the list small.
        m.retain(|(_, w)| w.upgrade().is_some());
        m.push((id, win.as_weak()));
    });

    let weak = win.as_weak();
    win.on_request_context_menu(move |x, y| {
        if let Some(w) = weak.upgrade() {
            show_volume_context_menu(&w, id, x, y);
        }
    });
}

/// Build and show the native (muda) right-click menu for a volume window at a
/// window-relative point. Blocks while the menu tracks (standard on macOS);
/// the chosen item's activation arrives through our global handler.
fn show_volume_context_menu(win: &VolumeWindow, id: u64, x: f32, y: f32) {
    use i_slint_backend_winit::WinitWindowAccessor;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let menu = Menu::new();
    menu.append_items(&[
        &MenuItem::with_id(format!("{ID_VOL_PREFIX}{id}.open"), "Open", true, None),
        &MenuItem::with_id(
            format!("{ID_VOL_PREFIX}{id}.explain"),
            "What is this File",
            true,
            None,
        ),
        &MenuItem::with_id(
            format!("{ID_VOL_PREFIX}{id}.delete"),
            "Delete Immediately…",
            true,
            None,
        ),
    ])
    .unwrap();

    win.window().with_winit_window(|winit_window| {
        if let Ok(handle) = winit_window.window_handle() {
            if let RawWindowHandle::AppKit(appkit) = handle.as_raw() {
                use muda::ContextMenu;
                // `x`/`y` are window-content-top-relative (what the Slint side
                // computes). muda converts the point for the NSView with
                // `view.height - y`, which — because Slint's content NSView is
                // flipped (top-left origin) — lands the menu at the mirrored
                // vertical position. Pre-flip `y` against the content height so
                // muda's conversion cancels out and the menu appears at the
                // click. The content height equals the window inner size in
                // logical pixels.
                let scale = winit_window.scale_factor();
                let content_h = winit_window.inner_size().to_logical::<f64>(scale).height;
                let pos = muda::dpi::Position::Logical(muda::dpi::LogicalPosition::new(
                    x as f64,
                    content_h - y as f64,
                ));
                // SAFETY: `ns_view` is a valid NSView pointer for the window
                // while the window handle is alive (we hold `winit_window`).
                unsafe {
                    menu.show_context_menu_for_nsview(appkit.ns_view.as_ptr(), Some(pos));
                }
            }
        }
    });
}

/// Route a `vol.<n>.<action>` id to the owning volume window's callback.
fn dispatch_volume(id: &str) {
    // Strip the prefix, then split "<n>.<action>".
    let rest = &id[ID_VOL_PREFIX.len()..];
    let Some((num, action)) = rest.split_once('.') else {
        return;
    };
    let Ok(n) = num.parse::<u64>() else {
        return;
    };
    let win = VOLUME_WINDOWS.with(|m| {
        m.borrow()
            .iter()
            .find(|(wid, _)| *wid == n)
            .and_then(|(_, w)| w.upgrade())
    });
    let Some(win) = win else {
        return;
    };
    match action {
        "open" => win.invoke_open_selection(),
        "explain" => win.invoke_explain_selection(),
        "delete" => win.invoke_delete_selection(),
        _ => {}
    }
}

/// Build the native macOS menu, install it as the application menu, and start
/// polling for menu events (routing them to the window's callbacks).
///
/// The returned [`Menu`] must be kept alive for the lifetime of the app, so the
/// caller should hold on to it (dropping it would tear the menu down).
pub fn install(window: &MainWindow) -> Menu {
    // The App menu, Edit and Help.
    let menu = menu_macos::standard("SpaceServal", Quit::System);

    // ---- File -----------------------------------------------------------
    // No document model yet; a Close Window keeps the menu non-empty and
    // behaves natively (Cmd-W).
    let file_menu = Submenu::new("File", true);
    // After the App menu, before Edit.
    menu.insert(&file_menu, 1).unwrap();
    file_menu
        .append_items(&[&PredefinedMenuItem::close_window(None)])
        .unwrap();

    // Install into the shared NSApp. Must run on the main thread (we are).
    menu.init_for_nsapp();

    install_event_handler(window);

    menu
}

/// Receive muda menu events and dispatch them to the window on the UI thread.
///
/// We register our own handler via [`MenuEvent::set_event_handler`] (the
/// pattern muda recommends for event-loop integrations). The handler runs on
/// the main thread; we hop onto the Slint event loop with
/// [`slint::invoke_from_event_loop`] before touching the window. Because we
/// disable Slint's default menu bar (see `app::run`), Slint never installs its
/// own handler, so ours is the one muda uses.
fn install_event_handler(window: &MainWindow) {
    let weak = window.as_weak();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        let weak = weak.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(window) = weak.upgrade() {
                dispatch(&window, &event.id);
            }
        });
    }));
}

/// Route a menu id to the corresponding window callback. Unknown ids (e.g. the
/// predefined Quit/Edit items, which macOS handles itself) are ignored.
fn dispatch(window: &MainWindow, id: &MenuId) {
    let id_str = id.as_ref();
    // Volume-window right-click items are routed to their own window.
    if id_str.starts_with(ID_VOL_PREFIX) {
        dispatch_volume(id_str);
        return;
    }
    match menu_macos::standard_item(id_str) {
        Some(StandardItem::About) => window.invoke_open_about(),
        Some(StandardItem::Settings) => window.invoke_open_settings(),
        Some(StandardItem::License) => window.invoke_open_license(),
        Some(StandardItem::Cut) => window.invoke_edit_cut(),
        Some(StandardItem::Copy) => window.invoke_edit_copy(),
        Some(StandardItem::Paste) => window.invoke_edit_paste(),
        Some(StandardItem::SelectAll) => window.invoke_edit_select_all(),
        // The system Quit is handled by macOS; nothing else is ours.
        Some(StandardItem::Quit) | None => {}
    }
}
