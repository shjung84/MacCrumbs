#![cfg(test)]
use std::fs;
use std::path::Path;

use super::ScanCtx;

pub fn write(p: &Path, n: usize) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, vec![0u8; n]).unwrap();
}

pub fn ctx_for(d: &tempfile::TempDir) -> ScanCtx {
    let mut ctx = ScanCtx::new(d.path().to_path_buf());
    ctx.running.clear();
    ctx
}
