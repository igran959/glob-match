use std::env;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use gmatch::matches;

fn main() {
    if let Err(err) = run() {
        eprintln!("gmatch: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let pattern = args.next().ok_or("usage: gmatch <pattern> [--root <dir>]")?;
    let mut root = PathBuf::from(".");
    while let Some(arg) = args.next() {
        if arg == "--root" {
            root = args.next().ok_or("--root needs a directory")?.into();
        } else {
            return Err(format!("unknown argument: {arg}").into());
        }
    }
    let mut found = Vec::new();
    for path in walk(&root)? {
        let rel = path.strip_prefix(&root)?;
        let rel = rel.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/");
        if matches(&pattern, &rel)? {
            found.push(rel);
        }
    }
    found.sort();
    found.dedup();
    for item in found {
        println!("{item}");
    }
    Ok(())
}

fn walk(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            files.extend(walk(&path)?);
        } else if path.is_file() {
            files.push(path);
        }
    }
    Ok(files)
}
