#![no_main]

use libfuzzer_sys::fuzz_target;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use vault::archive::{
    extract_entries_safely, validate_archive_member_path, ArchiveEntry, ArchiveEntryKind,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fuzz_target!(|data: &[u8]| {
    if data.is_empty() || data.len() > 128 * 1024 {
        return;
    }

    let raw_full = String::from_utf8_lossy(data);
    for kind in [
        ArchiveEntryKind::RegularFile,
        ArchiveEntryKind::Directory,
        ArchiveEntryKind::Symlink,
        ArchiveEntryKind::Hardlink,
    ] {
        let _ = validate_archive_member_path(raw_full.as_ref(), kind);
    }

    let mut parsed: Vec<(String, ArchiveEntryKind, &[u8])> = Vec::new();
    let mut cursor = data;
    while cursor.len() >= 4 && parsed.len() < 16 {
        let kind = match cursor[0] & 0x03 {
            0 => ArchiveEntryKind::RegularFile,
            1 => ArchiveEntryKind::Directory,
            2 => ArchiveEntryKind::Symlink,
            _ => ArchiveEntryKind::Hardlink,
        };
        let path_len = usize::from(cursor[1]);
        let content_len = usize::from(u16::from_le_bytes([cursor[2], cursor[3]]));
        cursor = &cursor[4..];
        let take_path = path_len.min(cursor.len());
        let path = String::from_utf8_lossy(&cursor[..take_path]).into_owned();
        cursor = &cursor[take_path..];
        let take_content = content_len.min(cursor.len());
        let contents = &cursor[..take_content];
        cursor = &cursor[take_content..];
        parsed.push((path, kind, contents));
    }

    if parsed.is_empty() {
        return;
    }

    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("rompilot-fuzz-vault-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let _guard = TempDirGuard(dir.clone());

    let entries: Vec<ArchiveEntry<'_>> = parsed
        .iter()
        .map(|(path, kind, contents)| ArchiveEntry {
            raw_path: path.as_str(),
            kind: *kind,
            contents,
        })
        .collect();

    if let Ok(paths) = extract_entries_safely(&dir, &entries) {
        if let Ok(canon_root) = fs::canonicalize(&dir) {
            for p in paths {
                assert!(
                    p.starts_with(&canon_root),
                    "extracted path escaped root directory"
                );
            }
        }
    }
});
