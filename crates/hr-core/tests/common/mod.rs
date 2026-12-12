//! Std-only test helpers shared by the ported tests and the parity harness.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub const LAB_CSV: &str = "people/ana/exams/labs/lab-results.csv";
pub const MEAS_CSV: &str = "people/ana/measurements.csv";
pub const LAB_MD: &str = "people/ana/exams/labs/2026-01-10_lab-check-up.md";
pub const IMG_MD: &str = "people/ana/exams/imaging/2026-02-01_us-abdomen.md";

/// The Go reference fixture, shared with `prototype/tools/validate`.
pub fn valid_fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../prototype/tools/validate/testdata/valid")
}

/// The schema v1 fixture: the Go fixture plus problems, actions, an
/// analysis, a timeline, `.health/method.toml` and an inbox file.
pub fn v1_fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/v1")
}

/// A temporary directory removed on drop.
pub struct TempDir(pub PathBuf);

impl TempDir {
    pub fn new() -> Self {
        static N: AtomicUsize = AtomicUsize::new(0);
        let p = std::env::temp_dir().join(format!(
            "hr-core-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        TempDir(p)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn root(&self) -> String {
        self.0.to_str().unwrap().to_string()
    }

    pub fn file(&self, rel: &str) -> PathBuf {
        self.0.join(rel)
    }

    /// Replaces the first occurrence of `old` (after normalizing CRLF).
    pub fn replace_in(&self, rel: &str, old: &str, new: &str) {
        let p = self.file(rel);
        let s = fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
        assert!(s.contains(old), "{rel} does not contain {old:?}");
        fs::write(&p, s.replacen(old, new, 1)).unwrap();
    }

    pub fn append_to(&self, rel: &str, text: &str) {
        let p = self.file(rel);
        let mut b = fs::read(&p).unwrap();
        b.extend_from_slice(text.as_bytes());
        fs::write(&p, b).unwrap();
    }

    pub fn write(&self, rel: &str, content: &[u8]) {
        let p = self.file(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, content).unwrap();
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy_tree(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for e in fs::read_dir(src).unwrap() {
        let e = e.unwrap();
        let target = dst.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &target);
        } else {
            fs::copy(e.path(), target).unwrap();
        }
    }
}

/// Copies the valid fixture into a fresh temporary directory.
pub fn copy_valid() -> TempDir {
    let t = TempDir::new();
    copy_tree(&valid_fixture(), t.path());
    t
}

/// Copies the schema v1 fixture into a fresh temporary directory.
pub fn copy_v1() -> TempDir {
    let t = TempDir::new();
    copy_tree(&v1_fixture(), t.path());
    t
}
