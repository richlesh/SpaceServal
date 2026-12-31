//! Duplicate-file finder.
//!
//! Pipeline (each stage only looks at what survived the previous one, so most
//! files are never read):
//! 1. Walk the tree (symlinks are never followed or reported).
//! 2. Group by exact size; unique sizes are dropped without reading anything.
//! 3. Hardlinks (same device+inode) collapse into one physical file.
//! 4. Partial hash (first and last 64 KiB) splits same-size groups cheaply.
//! 5. Full-file BLAKE3 hash confirms. Modified dates are ignored.
//!
//! Hashes are cached by path+size+mtime ([`crate::cache`]), so repeat runs only
//! read files that changed. BLAKE3 is used because it is a cryptographically
//! strong 256-bit hash (no practical collisions) several times faster than
//! SHA-256, which matters when the disk is fast.
//!
//! shortcut: hashing is single-threaded (disk-bound on most volumes); add a
//! worker pool if SSD-only use shows the hash as the bottleneck.
//! shortcut: hardlink detection needs inode numbers, so it is Unix-only; on
//! Windows hardlinked paths are reported as separate copies.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::cache::{Cached, HashCache};

/// Bytes hashed from each end of a file in the partial-hash stage.
pub const PARTIAL_BYTES: u64 = 64 * 1024;
const CHUNK: usize = 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Options {
    /// Ignore files smaller than this many bytes (empty files are never
    /// reported: they are all "identical" and free no space).
    pub min_size: u64,
    /// Stay on the starting directory's filesystem (Unix only).
    pub same_filesystem: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            min_size: 1,
            same_filesystem: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Walking,
    PartialHash,
    FullHash,
    Done,
}

#[derive(Clone, Debug)]
pub struct Progress {
    pub phase: Phase,
    /// Files seen by the walk so far.
    pub files_seen: u64,
    /// Bytes read/hashed so far in the current phase (cache hits count as done).
    pub bytes_done: u64,
    /// Bytes the current phase must cover (0 while walking).
    pub bytes_total: u64,
    /// File being processed.
    pub current: Option<PathBuf>,
}

/// One physical copy of the content: the file on disk plus any extra
/// hardlink names pointing at the same inode.
#[derive(Clone, Debug)]
pub struct Copy {
    /// All paths of this inode (first is the primary). More than one means
    /// hardlinks: removing one name frees nothing.
    pub paths: Vec<PathBuf>,
    pub modified: Option<SystemTime>,
}

/// A set of identical files (>= 2 physical copies).
#[derive(Clone, Debug)]
pub struct DuplicateSet {
    pub size: u64,
    /// BLAKE3 of the content, hex.
    pub hash: String,
    pub copies: Vec<Copy>,
}

impl DuplicateSet {
    /// Space freed by keeping one physical copy. Hardlinks share storage and
    /// are not counted.
    pub fn wasted_bytes(&self) -> u64 {
        self.size * (self.copies.len() as u64 - 1)
    }
}

#[derive(Debug, Default)]
pub struct Report {
    /// Largest wasted space first.
    pub sets: Vec<DuplicateSet>,
    /// Paths that could not be read (permissions, vanished files) and why.
    pub skipped: Vec<(PathBuf, String)>,
    pub files_scanned: u64,
    /// Bytes actually read from disk this run (0 when fully cached).
    pub bytes_hashed: u64,
    /// Files whose hash came from the cache.
    pub cache_hits: u64,
    pub cancelled: bool,
}

impl Report {
    pub fn total_wasted(&self) -> u64 {
        self.sets.iter().map(DuplicateSet::wasted_bytes).sum()
    }
}

struct FileInfo {
    path: PathBuf,
    size: u64,
    mtime_ns: i64,
    modified: Option<SystemTime>,
    /// (device, inode) where available.
    id: Option<(u64, u64)>,
}

/// A physical file after hardlink collapse.
struct Phys {
    info: FileInfo,
    extra_paths: Vec<PathBuf>,
}

/// Find duplicate files under `root`. `cache` is optional; `cancel` is polled
/// often; `progress` is called frequently (throttle in the caller).
pub fn find_duplicates(
    root: &Path,
    opts: &Options,
    cache: Option<&mut HashCache>,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(&Progress),
) -> Report {
    let mut rep = Report::default();
    let mut prog = Progress {
        phase: Phase::Walking,
        files_seen: 0,
        bytes_done: 0,
        bytes_total: 0,
        current: None,
    };

    // 1. Walk.
    let files = walk(root, opts, cancel, &mut rep, &mut prog, progress);
    rep.files_scanned = files.len() as u64;
    if cancel.load(Ordering::Relaxed) {
        rep.cancelled = true;
        return rep;
    }

    // 2. Group by size.
    let mut by_size: HashMap<u64, Vec<FileInfo>> = HashMap::new();
    for f in files {
        if f.size >= opts.min_size.max(1) {
            by_size.entry(f.size).or_default().push(f);
        }
    }

    // 3. Collapse hardlinks; keep only sizes with >= 2 physical files.
    let mut groups: Vec<Vec<Phys>> = Vec::new();
    for (_, list) in by_size {
        let phys = collapse_hardlinks(list);
        if phys.len() >= 2 {
            groups.push(phys);
        }
    }

    // 4. Partial hash.
    let mut stage = Stage {
        cache,
        cancel,
        rep: &mut rep,
    };
    let groups = stage.refine(groups, Phase::PartialHash, &mut prog, progress);
    // 5. Full hash.
    let groups = stage.refine(groups, Phase::FullHash, &mut prog, progress);
    if let Some(c) = stage.cache.as_deref_mut() {
        c.flush();
    }
    if cancel.load(Ordering::Relaxed) {
        rep.cancelled = true;
        return rep;
    }

    for g in groups {
        let size = g[0].0.info.size;
        let hash = g[0].1.clone();
        let copies = g
            .into_iter()
            .map(|(p, _)| {
                let mut paths = vec![p.info.path.clone()];
                paths.extend(p.extra_paths);
                Copy {
                    paths,
                    modified: p.info.modified,
                }
            })
            .collect();
        rep.sets.push(DuplicateSet { size, hash, copies });
    }
    rep.sets.sort_by(|a, b| {
        b.wasted_bytes()
            .cmp(&a.wasted_bytes())
            .then(a.hash.cmp(&b.hash))
    });
    prog.phase = Phase::Done;
    progress(&prog);
    rep
}

fn walk(
    root: &Path,
    opts: &Options,
    cancel: &AtomicBool,
    rep: &mut Report,
    prog: &mut Progress,
    progress: &mut dyn FnMut(&Progress),
) -> Vec<FileInfo> {
    let mut out = Vec::new();
    let root_dev = std::fs::metadata(root).ok().and_then(|m| dev_of(&m));
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            return out;
        }
        let rd = match std::fs::read_dir(&dir) {
            Ok(rd) => rd,
            Err(e) => {
                rep.skipped.push((dir, e.to_string()));
                continue;
            }
        };
        for entry in rd {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    rep.skipped.push((dir.clone(), e.to_string()));
                    continue;
                }
            };
            let path = entry.path();
            // symlink_metadata: never follow links.
            let meta = match std::fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(e) => {
                    rep.skipped.push((path, e.to_string()));
                    continue;
                }
            };
            let ft = meta.file_type();
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                if opts.same_filesystem && root_dev.is_some() && dev_of(&meta) != root_dev {
                    continue;
                }
                stack.push(path);
            } else if ft.is_file() {
                let mtime = meta.modified().ok();
                out.push(FileInfo {
                    size: meta.len(),
                    mtime_ns: mtime.map(to_ns).unwrap_or(0),
                    modified: mtime,
                    id: id_of(&meta),
                    path,
                });
                prog.files_seen = out.len() as u64;
                if out.len() % 256 == 0 {
                    prog.current = out.last().map(|f| f.path.clone());
                    progress(prog);
                }
            }
        }
    }
    prog.current = None;
    progress(prog);
    out
}

fn collapse_hardlinks(list: Vec<FileInfo>) -> Vec<Phys> {
    let mut out: Vec<Phys> = Vec::new();
    let mut seen: HashMap<(u64, u64), usize> = HashMap::new();
    for f in list {
        if let Some(id) = f.id {
            if let Some(&i) = seen.get(&id) {
                out[i].extra_paths.push(f.path);
                continue;
            }
            seen.insert(id, out.len());
        }
        out.push(Phys {
            info: f,
            extra_paths: Vec::new(),
        });
    }
    // Deterministic order for stable results.
    out.sort_by(|a, b| a.info.path.cmp(&b.info.path));
    out
}

struct Stage<'a> {
    cache: Option<&'a mut HashCache>,
    cancel: &'a AtomicBool,
    rep: &'a mut Report,
}

type Hashed = (Phys, String);

impl Stage<'_> {
    /// Hash every file of every group in `phase`, split each group by hash and
    /// drop groups left with a single file. The result carries the hex hash of
    /// the last stage run (partial hashes are only used to split groups).
    fn refine(
        &mut self,
        groups: Vec<Vec<impl IntoPhys>>,
        phase: Phase,
        prog: &mut Progress,
        progress: &mut dyn FnMut(&Progress),
    ) -> Vec<Vec<Hashed>> {
        let groups: Vec<Vec<Phys>> = groups
            .into_iter()
            .map(|g| g.into_iter().map(IntoPhys::into_phys).collect())
            .collect();
        prog.phase = phase;
        prog.bytes_done = 0;
        prog.bytes_total = groups
            .iter()
            .flatten()
            .map(|p| match phase {
                Phase::PartialHash => p.info.size.min(2 * PARTIAL_BYTES),
                _ => p.info.size,
            })
            .sum();
        progress(prog);

        let mut out = Vec::new();
        for group in groups {
            let mut split: HashMap<[u8; 32], Vec<Phys>> = HashMap::new();
            for p in group {
                if self.cancel.load(Ordering::Relaxed) {
                    return Vec::new();
                }
                match self.hash_one(&p, phase, prog, progress) {
                    Ok(d) => split.entry(d).or_default().push(p),
                    Err(_) if self.cancel.load(Ordering::Relaxed) => return Vec::new(),
                    Err(e) => self.rep.skipped.push((p.info.path.clone(), e.to_string())),
                }
            }
            for (d, g) in split {
                if g.len() >= 2 {
                    let hex = blake3::Hash::from_bytes(d).to_hex().to_string();
                    out.push(g.into_iter().map(|p| (p, hex.clone())).collect());
                }
            }
        }
        out
    }

    fn hash_one(
        &mut self,
        p: &Phys,
        phase: Phase,
        prog: &mut Progress,
        progress: &mut dyn FnMut(&Progress),
    ) -> std::io::Result<[u8; 32]> {
        let info = &p.info;
        let cached = self
            .cache
            .as_ref()
            .and_then(|c| c.get(&info.path, info.size, info.mtime_ns));
        let want_full = phase == Phase::FullHash;
        let weight = if want_full {
            info.size
        } else {
            info.size.min(2 * PARTIAL_BYTES)
        };
        if let Some(c) = &cached {
            let hit = if want_full { c.full } else { c.partial };
            if let Some(d) = hit {
                self.rep.cache_hits += 1;
                prog.bytes_done += weight;
                prog.current = Some(info.path.clone());
                progress(prog);
                return Ok(d);
            }
        }
        prog.current = Some(info.path.clone());
        let d = if want_full {
            hash_full(&info.path, self.cancel, &mut |n| {
                prog.bytes_done += n;
                self.rep.bytes_hashed += n;
                progress(prog);
            })?
        } else {
            let d = hash_partial(&info.path, info.size)?;
            prog.bytes_done += weight;
            self.rep.bytes_hashed += weight;
            progress(prog);
            d
        };
        if let Some(c) = self.cache.as_deref_mut() {
            let mut rec = Cached::default();
            if want_full {
                rec.full = Some(d);
            } else {
                rec.partial = Some(d);
            }
            c.put(&info.path, info.size, info.mtime_ns, &rec);
        }
        Ok(d)
    }
}

/// Lets `refine` take either fresh `Phys` groups or the `(Phys, hash)` pairs
/// produced by the previous stage.
trait IntoPhys {
    fn into_phys(self) -> Phys;
}
impl IntoPhys for Phys {
    fn into_phys(self) -> Phys {
        self
    }
}
impl IntoPhys for Hashed {
    fn into_phys(self) -> Phys {
        self.0
    }
}

fn hash_partial(path: &Path, size: u64) -> std::io::Result<[u8; 32]> {
    let mut f = File::open(path)?;
    let mut h = blake3::Hasher::new();
    // Mix in the size so equal-prefix files of different length can't match.
    h.update(&size.to_le_bytes());
    let mut buf = vec![0u8; PARTIAL_BYTES as usize];
    let head = size.min(PARTIAL_BYTES) as usize;
    f.read_exact(&mut buf[..head])?;
    h.update(&buf[..head]);
    if size > PARTIAL_BYTES {
        let tail = (size - PARTIAL_BYTES).min(PARTIAL_BYTES);
        f.seek(SeekFrom::End(-(tail as i64)))?;
        f.read_exact(&mut buf[..tail as usize])?;
        h.update(&buf[..tail as usize]);
    }
    Ok(*h.finalize().as_bytes())
}

fn hash_full(
    path: &Path,
    cancel: &AtomicBool,
    on_bytes: &mut dyn FnMut(u64),
) -> std::io::Result<[u8; 32]> {
    let mut f = File::open(path)?;
    let mut h = blake3::Hasher::new();
    let mut buf = vec![0u8; CHUNK];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Interrupted,
                "cancelled",
            ));
        }
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        on_bytes(n as u64);
    }
    Ok(*h.finalize().as_bytes())
}

fn to_ns(t: SystemTime) -> i64 {
    match t.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as i64,
        Err(e) => -(e.duration().as_nanos() as i64),
    }
}

#[cfg(unix)]
fn id_of(m: &std::fs::Metadata) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    Some((m.dev(), m.ino()))
}
#[cfg(not(unix))]
fn id_of(_: &std::fs::Metadata) -> Option<(u64, u64)> {
    None
}

#[cfg(unix)]
fn dev_of(m: &std::fs::Metadata) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    Some(m.dev())
}
#[cfg(not(unix))]
fn dev_of(_: &std::fs::Metadata) -> Option<u64> {
    None
}
