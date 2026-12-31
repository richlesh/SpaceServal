use std::fs::{self, File, FileTimes};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, UNIX_EPOCH};

use spaceserval_core::cache::HashCache;
use spaceserval_core::duplicates::{find_duplicates, Options, Report};

fn write(dir: &Path, name: &str, data: &[u8]) -> std::path::PathBuf {
    let p = dir.join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, data).unwrap();
    p
}

fn set_mtime(p: &Path, secs: u64) {
    let f = File::options().write(true).open(p).unwrap();
    f.set_times(FileTimes::new().set_modified(UNIX_EPOCH + Duration::from_secs(secs)))
        .unwrap();
}

fn run(root: &Path, cache: Option<&mut HashCache>) -> Report {
    find_duplicates(
        root,
        &Options::default(),
        cache,
        &AtomicBool::new(false),
        &mut |_| {},
    )
}

fn data(n: usize, seed: u8) -> Vec<u8> {
    (0..n)
        .map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed))
        .collect()
}

#[test]
fn finds_duplicates_ignoring_dates_and_names() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    let big = data(300_000, 1); // > 2 * partial window, exercises tail hash
    let a = write(r, "a/one.bin", &big);
    let b = write(r, "b/two.dat", &big);
    set_mtime(&a, 1_000_000);
    set_mtime(&b, 2_000_000_000);
    // Same size, same head and tail, different middle: must NOT match.
    let mut almost = big.clone();
    almost[150_000] ^= 0xff;
    write(r, "c/almost.bin", &almost);
    // Same size, different content.
    write(r, "c/other.bin", &data(300_000, 9));
    // Unique size, and empty files.
    write(r, "d/unique.bin", &data(1234, 3));
    write(r, "d/empty1", b"");
    write(r, "d/empty2", b"");
    // Small duplicate pair.
    write(r, "e/s1", b"hello world");
    write(r, "e/s2", b"hello world");

    let rep = run(r, None);
    assert!(!rep.cancelled);
    assert_eq!(rep.sets.len(), 2, "{:?}", rep.sets);
    let s = &rep.sets[0];
    assert_eq!(s.size, 300_000);
    assert_eq!(s.copies.len(), 2);
    assert_eq!(s.wasted_bytes(), 300_000);
    assert_eq!(rep.sets[1].size, 11);
    assert_eq!(rep.total_wasted(), 300_011);
    assert_ne!(s.copies[0].modified, s.copies[1].modified);
}

#[cfg(unix)]
#[test]
fn hardlinks_are_not_wasted_and_symlinks_are_ignored() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    let content = data(5000, 7);
    let orig = write(r, "orig", &content);
    fs::hard_link(&orig, r.join("hard")).unwrap();
    std::os::unix::fs::symlink(&orig, r.join("sym")).unwrap();

    // One inode (two names) + one symlink: nothing is wasted.
    let rep = run(r, None);
    assert!(rep.sets.is_empty(), "{:?}", rep.sets);

    // A real second copy: set has 2 physical copies, one with 2 names.
    write(r, "copy", &content);
    let rep = run(r, None);
    assert_eq!(rep.sets.len(), 1);
    let s = &rep.sets[0];
    assert_eq!(s.copies.len(), 2);
    assert_eq!(s.wasted_bytes(), 5000);
    assert_eq!(s.copies.iter().map(|c| c.paths.len()).max(), Some(2));
    let all: Vec<_> = s.copies.iter().flat_map(|c| &c.paths).collect();
    assert!(!all.iter().any(|p| p.ends_with("sym")));
}

#[cfg(unix)]
#[test]
fn unreadable_files_are_skipped_not_fatal() {
    use std::os::unix::fs::PermissionsExt;
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    let c = data(4000, 2);
    write(r, "x", &c);
    write(r, "y", &c);
    let locked = write(r, "z", &c);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    let rep = run(r, None);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o644)).unwrap();
    if File::open(&locked).is_ok() && rep.skipped.is_empty() {
        // Running as root: permissions are not enforced; nothing to assert.
        return;
    }
    assert_eq!(rep.sets.len(), 1);
    assert_eq!(rep.sets[0].copies.len(), 2);
    assert_eq!(rep.skipped.len(), 1);
    assert!(rep.skipped[0].0.ends_with("z"));
}

#[test]
fn cache_skips_rehash_until_file_changes() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    let c = data(200_000, 4);
    let a = write(r, "a", &c);
    write(r, "b", &c);
    let mut cache = HashCache::open_in_memory().unwrap();

    let first = run(r, Some(&mut cache));
    assert_eq!(first.sets.len(), 1);
    assert!(first.bytes_hashed > 0);
    assert_eq!(first.cache_hits, 0);
    assert!(!cache.is_empty());

    let second = run(r, Some(&mut cache));
    assert_eq!(second.sets.len(), 1);
    assert_eq!(
        second.bytes_hashed, 0,
        "everything should come from the cache"
    );
    assert!(second.cache_hits >= 4);

    // Change `a` (same size, new mtime and content): it must be re-hashed and no
    // longer match.
    let mut changed = c.clone();
    changed[100_000] ^= 1;
    fs::write(&a, &changed).unwrap();
    set_mtime(&a, 1_500_000_000);
    let third = run(r, Some(&mut cache));
    assert!(third.sets.is_empty());
    assert!(third.bytes_hashed > 0);
}

#[test]
fn cache_persists_on_disk() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path().join("data");
    let c = data(70_000, 5);
    write(&r, "a", &c);
    write(&r, "b", &c);
    let db = t.path().join("cache.sqlite");
    {
        let mut cache = HashCache::open(&db).unwrap();
        run(&r, Some(&mut cache));
    }
    let mut cache = HashCache::open(&db).unwrap();
    let rep = run(&r, Some(&mut cache));
    assert_eq!(rep.sets.len(), 1);
    assert_eq!(rep.bytes_hashed, 0);
}

#[test]
fn cancellation_returns_cancelled() {
    let t = tempfile::tempdir().unwrap();
    let c = data(10_000, 6);
    write(t.path(), "a", &c);
    write(t.path(), "b", &c);
    let cancel = AtomicBool::new(false);
    let rep = find_duplicates(t.path(), &Options::default(), None, &cancel, &mut |p| {
        if p.bytes_total > 0 {
            cancel.store(true, Ordering::Relaxed);
        }
    });
    assert!(rep.cancelled);
    assert!(rep.sets.is_empty());
}
