use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn find_artifact(candidates: &[PathBuf], filename: &str) -> Option<PathBuf> {
    for dir in candidates {
        let p = dir.join(filename);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"));
    let workspace_target = manifest_dir.join("../../target");

    let mut candidates = Vec::new();
    if let Some(profile_dir) = out_dir.ancestors().nth(3) {
        candidates.push(profile_dir.to_path_buf());
    }
    candidates.push(workspace_target.join("x86_64-pc-windows-msvc/release"));
    candidates.push(workspace_target.join("release"));

    for dir in &candidates {
        println!("cargo:rerun-if-changed={}", dir.join("onecord-launcher.exe").display());
        println!("cargo:rerun-if-changed={}", dir.join("onecord.dll").display());
    }

    embed_or_empty(&candidates, "onecord-launcher.exe", &out_dir.join("embedded_launcher.exe"));
    embed_or_empty(&candidates, "onecord.dll", &out_dir.join("embedded_onecord.dll"));
}

fn embed_or_empty(candidates: &[PathBuf], src_name: &str, dest: &Path) {
    if let Some(src) = find_artifact(candidates, src_name) {
        fs::copy(&src, dest).expect("Failed to copy embedded artifact into OUT_DIR");
    } else {
        fs::write(dest, b"").expect("Failed to write empty placeholder into OUT_DIR");
    }
}
