<div style="float: left;margin-right:10pt;">

![](assets/app_icon_256.png){width=256}

</div>

# SpaceServal User Guide

**Version 1.3.0**

SpaceServal is a cross-platform disk-usage visualizer for Linux, macOS, and Windows. It lists your mounted drives and lets you open any one of them in an explorer window that charts where the space is going as a pie chart. You can drill into folders, find the biggest files, learn what an unfamiliar file is, and permanently delete what you no longer need.

---

<div style="clear: left;">

## Table of Contents

- [Getting Started](#getting-started)
- [The Main Window](#the-main-window)
- [The Volume Explorer Window](#the-volume-explorer-window)
- [Menus](#menus)
- [Features](#features)
- [Settings](#settings)
- [File Locations](#file-locations)
- [Platform Support](#platform-support)
- [Troubleshooting](#troubleshooting)
- [License Key](#license-key)
- [License](#license)

---

## Getting Started

### Installing

SpaceServal is distributed as a native installer for each platform:

| Platform | Package |
|----------|---------|
| macOS | A signed `.app` bundle delivered in a `.dmg` disk image. Drag **SpaceServal** into your **Applications** folder. |
| Windows | An installer named `SpaceServal-<arch>-Setup` (separate builds for x64 and ARM64). It installs into the Program Files folder and adds a Start menu entry and an uninstaller. |
| Linux | A `.deb` package or an `.rpm` package. It installs the `spaceserval-gui` program in `/usr/bin`, a desktop entry (category **Utility**), and the application icon. |

SpaceServal needs no account and no internet connection. The only features that use the network are the optional links that open your web browser (the donation page, the issue tracker, and **Look up online** in the file explanation dialog).

### First Launch

1. Start SpaceServal. The main window opens and lists every mounted volume with its capacity and a usage bar.
2. If the program is not yet licensed, a donation reminder (the splash dialog) appears over the main window. Click **OK** or click outside the dialog to dismiss it. It also closes by itself after 20 seconds. See [License Key](#license-key).
3. **Double-click** a volume to open its explorer window. SpaceServal begins reading the top level of the volume and fills in the pie chart as sizes arrive.

![The main window listing three mounted volumes with usage bars and free space](assets/main_window.png)

*Screenshot setup: a Mac or PC with at least three volumes, for example the startup disk, an external drive, and (with **Show Network Shares** on) one network share. Use a light theme and the default font size.*

### A Five-Minute Tour

1. Double-click your main drive in the **Mounted volumes** list.
2. Look at the pie chart. The largest wedge is the folder or file using the most space.
3. Double-click the largest wedge (or its row in the list on the right) to move into that folder and see how its space is divided.
4. Click a row in the list to select it. Click the **?** button to learn what it is.
5. Click **↑ Up** to go back toward the top of the volume.

SpaceServal never changes anything on disk until you choose **Delete Immediately** and confirm.

---

## The Main Window

The main window is the starting point. It shows the application icon, the name and version, and then the **Mounted volumes** list.

![The main window with callouts for the volume name and mount point, usage bar, free and total space, Refresh button, and status line](assets/main_window_annotated.png)

### The Volumes List

Each row describes one mounted volume or mount point:

| Element | Meaning |
|---------|---------|
| Name (bold) | The volume label. If the volume has no label, the mount point path is shown instead. |
| Second line | The mount point (for example `/`, `/Volumes/Backup`, or `C:\`), then the file system type (for example `apfs`, `ntfs`, `ext4`), then the tags **removable** and/or **network** where they apply. |
| Usage bar | A thin bar that is filled in proportion to how much of the volume's capacity is used. |
| Right side | The free space (for example "412 GB free") and, under it, the total capacity ("of 926 GB"). |

Sizes use the units B, KB, MB, GB, TB, and PB, based on powers of 1024. Values of 100 or more show no decimals, values from 10 up show one decimal, and smaller values show two.

The list is sorted by mount path so the order stays stable. Rows highlight when the mouse is over them.

**To open a volume, double-click its row.** A single click does nothing in the main window. You can open as many explorer windows as you like, including several for the same volume.

### The Refresh Button

Click **Refresh** (top right of the list) to re-read the list of mounted volumes and their free space. Use it after you plug in or eject a drive, or mount a share. The list is read when the program starts and when you click **Refresh** or change the **Show Network Shares** setting. It does not update by itself.

If no volumes can be found, the list area shows "No mounted volumes found."

### Which Volumes Are Listed

- **Local volumes** are always listed.
- **Removable drives** (USB sticks, external disks, SD cards) are always listed, even when network shares are hidden.
- **Network shares** (SMB/CIFS, NFS, AFP, WebDAV, SSHFS and similar remote file systems) are listed only when **Show Network Shares** is turned on in [Settings](#settings). They carry the **network** tag. Querying a share that is unreachable can take a long time, so SpaceServal waits only a limited time for each share to report its size and then moves on, rather than freezing the window.
- **macOS:** the hidden "Data" half of the startup disk (`/System/Volumes/Data`) is not listed separately. Finder shows one "Macintosh HD", and so does SpaceServal. Removable volumes that the standard drive listing misses (for example disks behind some USB or Thunderbolt bridges and SD card readers) are found by a second scan, so they still appear. Volumes that Finder hides are also hidden here.
- **Linux:** network file systems are read from the system's mount table.
- **Windows:** mapped network drive letters are included when network shares are enabled.

### The Status Line

A line of small gray text at the bottom of the main window shows the result of the last action: "Settings saved.", "License saved. Thank you!", or an error message if settings could not be written.

---

## The Volume Explorer Window

Double-clicking a volume opens its explorer window. The window title is "SpaceServal — " followed by the volume name (for the startup disk, its mount point `/`). The window can be resized (minimum 520 × 420 pixels) and takes on the theme and font size of the main window at the time it was opened.

![A volume explorer window showing the pie chart, the list with one folder selected, the toolbar buttons, and the path bar](assets/volume_explorer.png)

*Screenshot setup: open a folder with a mix of large and small items, for example `/Users/Shared/Gutenberg` (about 70 entries of varied size). Select one row so that the toolbar icons are enabled.*

### Window Layout

| Area | Contents |
|------|----------|
| Header (top) | The **↑ Up** button, the volume name in large type, and four icon buttons: **Open**, **What is this File**, **Delete Immediately**, and **Refresh**. |
| Pie chart (left) | One wedge for each item directly inside the current folder. |
| List (right) | One row for each wedge, with a colored swatch, the name, and details. |
| Path bar (bottom) | The full path of the folder currently shown. |

### The Pie Chart

- Each wedge represents one **immediate child** (file or folder) of the current folder. The wedge's angle is proportional to its **size on disk**.
- The first wedge starts at 12 o'clock and wedges proceed clockwise from largest to smallest.
- The color of a wedge depends on where it starts on the circle. It runs through the color wheel, so the first wedge is red and the colors change gradually around the circle. The same color appears on the swatch beside the matching list row.
- **Hover** over a wedge to see its name in a small tooltip next to the pointer.
- **Click** a wedge to select its row. Hold **Shift** or **Ctrl/Cmd** while clicking to extend the selection (see [Selecting Items](#selecting-items)).
- **Double-click** a wedge that is a folder to open it.
- **Right-click** a wedge to select it (if it is not already selected) and open the context menu.
- If a folder is empty or cannot be read, the chart area shows "Empty or unreadable".
- While a scan is running, an animated "Working…" indicator pulses at the bottom of the chart.

### The "Other" Wedge

At most **60** individual wedges are drawn. If a folder contains more items than that, the smallest ones are combined into one final wedge named **Other (N items)**, which shows the combined size and percentage. This keeps folders with thousands of tiny files readable. The **Other** row and wedge cannot be selected, opened, explained, or deleted. To work with one of the combined items, delete or move larger items first, or look at the folder in your file manager.

### The List

Each row shows:

- A colored swatch matching its wedge.
- The **name**. Folders are shown in bold with a trailing `/`.
- A detail line: **size on disk • percentage of the folder • last-modified date** (as `YYYY-MM-DD`; omitted if the system does not provide a date).

Rows are sorted from the largest to the smallest. The list scrolls when there are more rows than fit.

### Size on Disk

SpaceServal reports **size on disk**, which is the space the item actually occupies (allocated blocks), not the length of its contents. Because of this:

- A tiny file still takes at least one block (commonly 4 KB), so many small files add up to more than their contents suggest.
- Sparse or compressed files can occupy less than their logical length.
- The size of a folder is the sum of everything beneath it, including the folder entries themselves.
- Symbolic links are counted as links (a few bytes), never as the file or folder they point to. SpaceServal does not follow links, so it cannot double-count or leave the tree.
- Items that cannot be read (for example because of permissions) are skipped and not counted.
- If a file system reports an impossible block count, SpaceServal falls back to the file's logical length instead of showing absurd sizes.

Your file manager may show different numbers (it may use logical length or a different base such as 1000), and hard links, snapshots, and purgeable space can make totals differ from the free-space numbers on the main window.

### Volume Boundaries

A scan never crosses into another volume. If a folder is the mount point of another disk, it is listed at its own small size and its contents are not added. This means a scan of `/` on Linux or macOS does not absorb `/mnt`, `/media`, or `/Volumes/*`. On macOS, the startup disk and its Data volume are treated as one volume (as Finder does), so scanning `/` includes `/Users` and `/Applications`, but not the hidden system volumes under `/System/Volumes`.

### Scanning: Streaming, Parallel, and Cached

- **Streaming.** Rows appear immediately for files and folders, and the folders grow and re-sort as their sizes are computed. You do not wait for the whole scan before you see results.
- **Parallel.** Folder sizes are computed on a pool of worker threads (up to your computer's number of processor threads), so one slow folder does not hold up the others. The window stays responsive.
- **Cached.** A folder that has been fully scanned is remembered. Going **Up** and back down, or revisiting a folder, shows it instantly without touching the disk. Up to 512 folders are cached; when the limit is reached the cache is cleared.
- **Fresh start.** Every time you open an explorer window, results cached under that volume from earlier sessions are discarded so you never see stale sizes.
- Starting a new navigation while a scan is running abandons the old scan's display, so a slow scan never overwrites the folder you are looking at now.

### Moving Around

| Action | How |
|--------|-----|
| Open a folder | Double-click its wedge or its row. Double-clicking a file does nothing. |
| Go up one level | Click **↑ Up**. It is disabled at the top of the volume; SpaceServal never goes above the volume's root. |
| See where you are | Read the path bar at the bottom. |
| Re-read from disk | Click the **Refresh** icon (see below). |

### Selecting Items

You can select rows in the list or wedges in the pie chart. Both stay in sync, and a selected row scrolls into view if it is off screen.

| Action | Result |
|--------|--------|
| Click | Selects only that item. |
| **Shift**+click | Selects the continuous range from the last item you clicked (the anchor) to this one. |
| **Ctrl**+click (Windows/Linux) or **Cmd**+click (macOS) | Adds or removes just that item, leaving the others selected. |
| **Ctrl+A** / **Cmd+A** | Selects every selectable row (everything except the **Other** row). |

Selected rows are shown with a highlighted background. Selection is cleared whenever you change folder or a scan is refreshed.

### The Toolbar Buttons

The square icon buttons in the header have tooltips that appear when you hover. **Open**, **What is this File**, and **Delete Immediately** are dimmed until at least one item is selected. They do exactly the same things as the right-click menu.

| Button | Action |
|--------|--------|
| Open folder icon – **Open** | Opens each selected item with your operating system: files open in their default application, and folders open in your file manager (Finder, Explorer, or the default Linux file manager). |
| Question mark – **What is this File** | Shows an explanation of each selected item. See [What Is This File](#what-is-this-file). |
| Trash can (red) – **Delete Immediately** | Starts a permanent delete of the selected items, after confirmation. See [Deleting](#deleting). |
| Two overlapping squares – **Find Duplicates** | Opens the [Find Duplicates](#finding-duplicates) window for the folder currently shown. It is dimmed while a scan is running. |
| Circular arrow – **Refresh** | Throws away the stored scan for the current folder and everything below it, and re-reads the folder from disk. It does not need a selection. It is dimmed while a scan is running. |

### The Context (Right-Click) Menu

Right-click a row or a wedge to select it (if it is not already part of the selection) and open a menu with three commands, which apply to the whole selection:

- **Open**
- **What is this File**
- **Delete Immediately…**

![The right-click menu on a folder row with Open, What is this File, and Delete Immediately…](assets/context_menu.png)

*Screenshot setup: select a folder row in the explorer and right-click it so the three-item menu shows.*

### What Is This File

**What is this File** opens a dialog with a card for each selected item:

| Field | Meaning |
|-------|---------|
| Name (bold) | The file or folder name. |
| Format | A short name for the type, for example "PNG image", "Windows executable", or "Folder — Rust build output". |
| Used for | What this kind of file does. |
| Safe to delete? | Cautious guidance for the typical case. |
| **Look up online →** | Opens your web browser to a reference page: the fileinfo.com page for the file's extension, or a web search for the name when the extension is missing or the item is a folder. |

![The What is this File dialog with cards for a cache folder, a PDF document, and a ZIP archive](assets/what_is_this_file.png)

*Screenshot setup: in the explorer, select a `.zip` or `.pdf` file and a folder named `cache` or `node_modules` (create a sample folder if needed), then choose **What is this File**.*

The explanations come from a built-in, offline knowledge base, so the dialog works without a network connection. It recognizes:

- **Well-known folders by name:** `node_modules`, `target` (Rust build output), `.git`, `cache`, and the Windows `WinSxS` component store. Any other folder gets a generic description.
- **File types by extension:** executables and libraries (`exe`, `dll`, `dylib`, `so`, `app`), installers and packages (`dmg`, `pkg`, `msi`), archives (`zip`, `tar`, `gz`, `tgz`, `bz2`, `xz`, `7z`, `rar`), images (`png`, `jpg`, `jpeg`, `gif`, `svg`, `heic`, `webp`, `bmp`, `tiff`, `tif`, `ico`), audio (`mp3`, `aac`, `flac`, `wav`, `m4a`, `ogg`), video (`mp4`, `mov`, `mkv`, `avi`, `m4v`, `webm`), documents (`pdf`, `doc`, `docx`, `xls`, `xlsx`, `ppt`, `pptx`, `txt`, `md`, `rtf`, `csv`), source code (`rs`, `c`, `h`, `cpp`, `py`, `js`, `ts`, `java`, `go`, `swift`, `kt`), configuration (`json`, `toml`, `yaml`, `yml`, `xml`, `ini`, `conf`), logs, temporary and backup files (`log`, `tmp`, `temp`, `bak`, `old`), caches (`cache`), the macOS `.DS_Store` file, disc images (`iso`), and Windows `sys` files.
- **Anything else** is described as an unrecognized file type with the advice to check what it belongs to before deleting.

The advice is deliberately conservative and describes the typical case only. For example, the `.git` folder is marked as not safe to delete because it holds a repository's entire history, and `.dll` and `.sys` files are marked "do not delete". Always treat the advice as a starting point.

Press **Esc**, click **Close**, or click outside the dialog to close it.

### Finding Duplicates

Click the **Find Duplicates** button to search the folder currently shown (and everything below it) for files with identical contents. Names and modified dates are ignored, so a copy with a different date is still found. Navigate to the volume's top folder first to search the whole volume.

1. A new window opens and the search starts at once. A progress bar shows folder scanning, then checksumming. Click **Cancel** to stop; click **Search Again** to run it again.
2. Results are grouped into sets. Each set heading shows how many copies exist, the file size, and the **wasted** space (the size times all copies but one). Each copy shows its path and modified date.
3. Use **Open** to open a copy, or **Reveal** to show it in Finder / Explorer.
4. Tick the copies you want to remove, or use **Keep Newest**, **Keep Oldest**, or **Keep Shortest Path** to tick all but one copy in every set. You can never tick every copy of a set.
5. Click **Move N to Trash…**, check the list, and confirm. Files go to the Trash / Recycle Bin and can be restored from there. This feature never deletes permanently and never deletes by itself.

How it works and what to know:

- Only files of the same size are compared. Candidates are narrowed with a quick hash of the start and end of each file, then confirmed with a full BLAKE3 checksum of the whole file. Empty files are ignored.
- **Hardlinks:** several names for the same file on disk use the space once, so they are shown as one copy ("+N hardlink(s)") and are not counted as wasted space. Trashing such a copy moves all of its names.
- **Symbolic links** are never followed or listed. The search stays on the same drive as the starting folder.
- Files that cannot be read (for example no permission) are skipped and counted in the status line; the search continues.
- Checksums are remembered in a local database, matched on path, size, and modified time. A repeat search only reads files that are new or changed, so it is much faster. If the database cannot be opened, the search still works, just without the speed-up.

### Deleting

> **Warning: deletion is permanent.** **Delete Immediately** does **not** move items to the Trash or Recycle Bin, and it **cannot be undone**. Folders are removed together with everything inside them.

1. Select one or more items.
2. Click the trash button, press the **Delete Immediately…** item in the right-click menu, or choose it from the **File** menu (Windows and Linux).
3. A confirmation dialog titled **Delete immediately?** lists every item that will be removed, and notes that folders include their contents. Check the list carefully.
4. Click **Delete Permanently** to proceed, or **Cancel** (or press **Esc**, or click outside the dialog) to abort.
5. SpaceServal deletes the items in the background, working on several at once for speed, so the window stays usable even for very large folders.
6. A **Delete results** dialog then lists what was **Deleted** and what **Could not delete**, with the reason for each failure (for example "Permission denied"). Click **Close** to dismiss it.
7. The current folder is then re-scanned from disk so the chart shows the new sizes.

![The Delete immediately? confirmation dialog listing two files and a folder](assets/delete_confirm.png)

*Screenshot setup: create a disposable folder with a few sample files (for example copies of a few Gutenberg text files), select two of them in the explorer, and click the trash button. Do **not** click Delete Permanently for the screenshot unless the files are copies.*

![The Delete results dialog with two deleted files and one folder that could not be deleted](assets/delete_results.png)

*Screenshot setup: confirm the delete of the disposable copies. To also show the "Could not delete" section, include a file in a read-only folder.*

Things to know before deleting:

- Items that cannot be removed (for example system files, files in use on Windows, or items you lack permission to delete) are reported and left alone. The rest of the selection is still deleted.
- SpaceServal does not ask for administrator rights. It can delete only what your user account is allowed to delete.
- Deleting a symbolic link removes the link, not what it points to.
- Free space on the main window does not update until you click **Refresh** there.

---

## Menus

SpaceServal uses a native application menu. The menus differ slightly between platforms because macOS has a system-wide menu bar with an application menu, while Windows and Linux show a menu bar at the top of each window.

### macOS

The menu bar is at the top of the screen and is shared by all SpaceServal windows.

| Menu | Item | Description |
|------|------|-------------|
| **SpaceServal** | About SpaceServal | Opens the About dialog. |
| | Settings… (**Cmd+,**) | Opens the Settings dialog. |
| | Services, Hide SpaceServal, Hide Others, Show All, Quit SpaceServal | The standard macOS items. |
| **File** | Close Window (**Cmd+W**) | Closes the front window. |
| **Edit** | Undo, Redo | Standard. |
| | Cut, Copy, Paste, Select All (**Cmd+X / C / V / A**) | Edit text in dialog fields such as the license email and key. |
| **Help** | License Key… | Opens the License Key dialog. |

On macOS the volume explorer window has no extra menu items of its own. Use the toolbar buttons or the right-click menu for **Open**, **What is this File**, and **Delete Immediately…**.

### Windows and Linux

Each window has its own menu bar.

**Main window**

| Menu | Item | Description |
|------|------|-------------|
| **SpaceServal** | About SpaceServal | Opens the About dialog. |
| | Settings… | Opens the Settings dialog. |
| | Quit | Quits SpaceServal (closing all windows). |
| **File** | Close Window | In the main window this also quits the program. |
| **Edit** | Cut, Copy, Paste, Select All | Edit text in dialog fields. |
| **Help** | License Key… | Opens the License Key dialog. |

**Volume explorer window** has one menu:

| Menu | Item | Description |
|------|------|-------------|
| **File** | Open | Opens the selected items. Enabled only when something is selected. |
| | What is this File | Explains the selected items. |
| | Delete Immediately… | Starts a permanent delete of the selected items. |

![Windows menu bar – suggested file: assets/menu_windows.png](assets/menu_windows.png)

*Screenshot setup: on Windows or Linux, open the **SpaceServal** menu in the main window.*

### The About Dialog

The About dialog shows the application icon, the name and version, the copyright notice ("©2026 Richard Lesh"), "Built with Slint", and two links: **Glowing Cat Software** (the product page) and **Report issues on GitHub**. If the program is licensed, it also shows "Thank you for donating to Glowing Cat Software!". Click **OK** to close it.

![The About dialog with the version, copyright, and links](assets/about_dialog.png)

### Keyboard Shortcuts

| Shortcut | Where | Action |
|----------|-------|--------|
| **Cmd+,** | macOS, any window | Open Settings. |
| **Cmd+W** | macOS | Close the front window. |
| **Cmd+Q** | macOS | Quit. |
| **Ctrl+A** / **Cmd+A** | Volume explorer | Select all rows. |
| **Shift**+click | Volume explorer | Select a range. |
| **Ctrl**+click / **Cmd**+click | Volume explorer | Add or remove one item from the selection. |
| **Esc** | Explanation, confirmation, and results dialogs | Close the dialog (in the confirmation dialog this cancels the delete). |
| **Enter** | License Key dialog | Save, when the key is valid and the key field has focus. |
| **Cmd/Ctrl + X, C, V, A** | Dialog text fields | Cut, copy, paste, select all. |

---

## Features

### Disk Overview

- Lists every mounted drive or mount point with its label, file system, free space, capacity, and a usage bar.
- Always shows removable drives. Optionally shows network shares.
- Opens as many independent explorer windows as you want.

### Pie-Chart Explorer

- Charts the contents of any folder by size on disk, with a color-coded list beside it.
- Drill down by double-clicking, climb back with **↑ Up**, and see the full path at all times.
- Streaming, parallel, cached scanning, with a manual **Refresh**.
- Never crosses into another volume and never follows symbolic links.

### Understand Before You Delete

- **What is this File** gives an offline explanation and a safety hint, plus a **Look up online** link for anything unfamiliar.

### Clean Up

- Multi-select with click, **Shift**, and **Ctrl/Cmd**, or **Select All**.
- **Open** the selection in the default application or file manager.
- **Delete Immediately** with a confirmation list and a results report, running in the background.
- **Find Duplicates** finds files with identical contents (even with different names or dates), groups them into sets with the wasted space, and moves the copies you choose to the Trash / Recycle Bin. At least one copy of every set is always kept.

### Appearance

- Light and Dark themes, with a live preview in Settings.
- Font size: System, Small, Medium, or Large.
- Highlight and button-press colors follow your operating system's accent color (macOS, Windows, and Linux desktops that publish an accent color).

### Suggested Workflows

**Find what is filling a drive**

1. Double-click the full drive.
2. Double-click the biggest wedge, then the biggest wedge inside that, until you reach the culprit.
3. Select the item and choose **What is this File** to decide whether it is needed.

**Clear out old build and cache folders**

1. Open your projects folder.
2. Select every `node_modules`, `target`, or `cache` folder (use **Ctrl/Cmd+click**).
3. Choose **What is this File** to confirm they can be rebuilt, then **Delete Immediately…**.

**Reclaim space taken by duplicate files**

1. Open the drive and navigate to the folder you want to check (the top folder searches the whole volume).
2. Click **Find Duplicates** and wait for the search to finish.
3. Click **Keep Newest**, **Keep Oldest**, or **Keep Shortest Path**, or tick copies by hand.
4. Click **Move N to Trash…** and confirm. You can restore anything from the Trash if you change your mind.

**Review an external drive before reformatting**

1. Plug in the drive and click **Refresh** on the main window.
2. Open it and look at the largest items. Use **Open** to preview files in their own applications.

---

## Settings

Open **Settings** from the **SpaceServal** menu: **SpaceServal > Settings…** on macOS (**Cmd+,**) and **SpaceServal > Settings…** on Windows and Linux.

![The Settings dialog with Theme, Font Size, and Show Network Shares](assets/settings_dialog.png)

| Setting | Choices | Description |
|---------|---------|-------------|
| **Theme** | Light, Dark | Chooses the color scheme. Dark is the default. The change is previewed immediately in the main window. |
| **Font Size** | System, Small, Medium, Large | **System** uses your operating system's standard UI font size (13 points if it cannot be read). **Small** is 12, **Medium** is 15, and **Large** is 18 points. Previewed immediately. |
| **Show Network Shares** | On or off (off by default) | When on, network shares appear in the volumes list. |

Click **Save** to keep the changes (the status line shows "Settings saved." and the volumes list is refreshed if the network setting changed). Click **Cancel** or click outside the dialog to discard the changes: the theme and font size return to what they were when you opened the dialog.

Explorer windows that are already open keep the theme and font size they had when they were opened. Close and reopen them to apply a new setting.

---

## File Locations

| File | Location | Purpose |
|------|----------|---------|
| Settings | `~/.config/glowingcat/spaceserval-settings.json` (on Windows, `.config\glowingcat\spaceserval-settings.json` in your user folder) | Theme, font size, Show Network Shares, and your saved license email and key. The file is readable only by you. |
| Older settings | `~/.spaceserval-settings.json` | Used by early versions. It is moved to the location above automatically the first time a newer version runs. |
| Checksum cache | `~/.config/glowingcat/spaceserval-hashes.sqlite` (on Windows, `.config\glowingcat\spaceserval-hashes.sqlite` in your user folder) | File path, size, modified time, and checksums, used by [Find Duplicates](#finding-duplicates) to skip unchanged files. Safe to delete; it is rebuilt as needed. |
| Application | macOS: `SpaceServal.app` in Applications. Windows: `SpaceServal` in Program Files. Linux: `/usr/bin/spaceserval-gui`. | The program. |

SpaceServal does not store scan results or a history of deleted items on disk. The explorer's scan cache lives in memory only and disappears when you quit. The only other file it keeps is the Find Duplicates checksum cache above.

To reset all settings (including the license), quit SpaceServal and delete `spaceserval-settings.json`.

---

## Platform Support

| Platform | Status |
|----------|--------|
| macOS (Intel x64 and Apple Silicon ARM64) | Full support |
| Windows (x64 and ARM64) | Full support |
| Linux (x64 and ARM64) | Full support |

SpaceServal is written in Rust with the Slint user-interface toolkit.

### Platform-Specific Notes

**macOS:**
- The menu bar is in the system menu bar. About, Settings, and Quit are in the **SpaceServal** menu; **License Key…** is under **Help**.
- The right-click menu is a native macOS menu.
- Protected folders (such as parts of your Library, Mail, or other apps' data) may be unreadable unless you grant SpaceServal **Full Disk Access** in **System Settings > Privacy & Security**. Without it, those folders are skipped or appear smaller than they are.

**Windows:**
- Mapped network drive letters appear when **Show Network Shares** is on.
- The `WinSxS` folder reports its apparent size; much of it is hard links, so its real size is smaller. Do not delete it directly. Use Windows Disk Cleanup or DISM.
- A file that is open in another program cannot be deleted and is reported in **Could not delete**.

**Linux:**
- Network file systems (NFS, CIFS/SMB, SSHFS and others) are found from the mount table.
- Theme accent color and font size are read from the desktop settings when the desktop publishes them (GNOME portal); otherwise defaults are used.
- Required libraries on Debian/Ubuntu-style systems include fontconfig, X11, xkbcommon, and OpenGL. The installer packages declare them.

---

## Troubleshooting

| Problem | What to do |
|---------|-----------|
| A drive is missing from the list | Click **Refresh**. If the drive is a network share, turn on **Show Network Shares** in Settings. Volumes that the operating system marks as hidden (for example macOS system volumes) are not listed. |
| A network share is listed without sizes, or the list takes a while to appear | The share may be unreachable. SpaceServal waits only a limited time per share. Disconnect the stale share or turn off **Show Network Shares**. |
| The chart says "Empty or unreadable" | The folder is empty, or your account lacks permission to read it. On macOS, grant **Full Disk Access** to SpaceServal. |
| The numbers are smaller than I expected | Folders you cannot read are skipped. Run with permissions that can read them (macOS: Full Disk Access). |
| The numbers differ from my file manager | SpaceServal reports size on disk (allocated space), counts a link as a link, and does not cross into other volumes. See [Size on Disk](#size-on-disk). |
| Sizes look stale after I changed files outside SpaceServal | Click the **Refresh** icon in the explorer. Reopening the explorer window also starts with a clean cache. |
| Free space on the main window did not change after deleting | Click **Refresh** on the main window. |
| The toolbar buttons are dimmed | **Open**, **What is this File**, and **Delete Immediately** need a selection. **Refresh** is dimmed while a scan is running. |
| "Working…" stays on screen a long time | Large volumes take time. Rows and wedges update as they are computed, so you can start working with what is already shown. |
| Deleted items show under "Could not delete" | The reason is shown after the name, usually permission denied or a file in use. Close the program that is using it or change its permissions, then try again. |
| I deleted something by mistake | Deletion bypasses the Trash and Recycle Bin. Restore from a backup or use a file-recovery tool right away, and avoid writing to that drive in the meantime. |
| Double-clicking a file does nothing | Only folders open in the explorer. Select the file and click **Open** to open it in its own application. |
| The "Other" row cannot be selected | It is a combined slice of the smallest items. See [The "Other" Wedge](#the-other-wedge). |
| A newly set theme or font size did not change an open explorer window | Close and reopen the explorer window. |
| The license is rejected | See the troubleshooting table in [License Key](#license-key). |
| Menu clicks do nothing on macOS | Quit and restart SpaceServal. If the problem repeats, report it using the link below. |

### Feature Requests and Bug Reporting

You may report issues and request new features using our [GitHub issue tracker](https://github.com/richlesh/SpaceServal/issues). Include your operating system, the SpaceServal version (from the About dialog), and the steps that lead to the problem.

---

## License Key

SpaceServal is free and open source software (GNU General Public License v3.0). A license key is optional. It supports the continued development of the software, and entering one removes the registration reminder: the splash screen shown when the app starts while it is unlicensed.

### How to Obtain a License Key

1. Open the purchase page in your web browser. You can reach it from the **License Key** dialog (click the link **Donate at Glowing Cat Software to get a license key.**) or from the donation link in the startup splash.
2. Complete the purchase using **the email address you want the key tied to**. The key is generated from that address, so use one you can still find later.
3. Keep the license key you receive and the email address you used. Together they are your license.

The key is **16 characters** (letters and digits), usually written in four groups of four: `XXXX-XXXX-XXXX-XXXX`.

### Entering Your License Key

1. Open the **License Key** dialog with **Help > License Key…** (see [Where to Find the License Key Dialog](#where-to-find-the-license-key-dialog)).
2. Type or paste the **email address** you used for the purchase into the first field.
3. Type or paste the **16-character license key** into the second field. You can paste it with or without dashes, in upper or lower case. The dialog adds the dashes and capital letters for you.
4. When the email and key match, the **Save** button becomes active. Click **Save**.
5. The dialog closes and the status line of the main window shows "License saved. Thank you!". The registration reminder is gone from now on, and **About** shows that the app is licensed.

![The License Key dialog filled in with a made-up email address and key](assets/LicenseKeyDialog.png)

*Screenshot setup: open **Help > License Key…** and type a made-up address such as `someone@example.com` and a made-up key. Never show a real key.*

Use **Cancel** (or click outside the dialog) to close it without saving. **Enter** in the key field also saves once the key is valid.

The email address is not case-sensitive and extra spaces before or after it are ignored. Your license key is checked on your own computer, so no internet connection is needed to enter it.

### Where Your License Is Stored

Your email address and license key are saved in the app's settings file, in a folder named `glowingcat` inside the `.config` folder of your home folder:

| System | Location |
|--------|----------|
| macOS and Linux | `~/.config/glowingcat/spaceserval-settings.json` |
| Windows | `.config\glowingcat\spaceserval-settings.json` in your user folder (`C:\Users\<you>`) |

The key is remembered between sessions. To move a license to another computer, enter the same email and key there. To remove a license from this computer, delete the license entries from the settings file while the app is closed (or delete the settings file, which also resets your other settings).

### Where to Find the License Key Dialog

In SpaceServal the dialog is under **Help > License Key…** on macOS, Windows, and Linux. On macOS the menu bar is at the top of the screen. On Windows and Linux the **Help** menu is in the menu bar of the main window.

### License Troubleshooting

| Problem | What to do |
|---------|-----------|
| **Save** stays gray | The email and key do not match. Check that the email is exactly the address used for the purchase (watch for typos and for a different address than the one you expected), and that the key has 16 characters. |
| Pasted key looks different | That is normal: the dialog removes characters that are not letters or digits, makes letters uppercase, and adds a dash after every fourth character. |
| The reminder still appears after saving | Close and reopen the app, then open **About** to confirm it says the app is licensed. Re-enter the email and key if it does not. |
| The license is gone after reinstalling or on a new computer | Settings live in your home folder, not in the app. Enter the same email and key again. |
| You cannot find your key | Search your mailbox for the purchase receipt. If it is not there, contact Glowing Cat Software at [glowingcatsoftware.com](https://glowingcatsoftware.com) or through the app's GitHub issue tracker. |

### Why Support Open Source?

SpaceServal is released under the GNU General Public License v3.0, which means it is free to use, study, modify, and share. Open source software like this is often maintained by small teams or individuals who rely on community support to keep improving it.

Purchasing a license key, even though the software is free, directly funds:

- **Ongoing development**: new features, platform support, and other enhancements
- **Bug fixes and maintenance**: keeping the app stable across macOS, Windows, and Linux
- **Long-term sustainability**: ensuring the project remains actively maintained

If SpaceServal is useful to you, considering a license purchase is a meaningful way to help sustain the open source ecosystem.

---

## License

SpaceServal is © 2026 Glowing Cat Software, released under the GNU General Public License v3.0.
