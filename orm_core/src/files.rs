use std::{fs, path::{Path, PathBuf}};
use crate::Result;

pub fn sorted(dir: &Path, extension: &str) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == extension) { found.push(path); }
    }
    found.sort();
    Ok(found)
}

pub fn format_version(n: usize) -> Result<String> {
    if n == 0 {
        return Err("el número de migración debe ser mayor a 0".into());
    }
    if n <= 9999 {
        return Ok(format!("{n:04}"));
    }

    let offset = n - 10000;
    let letter_idx = offset / 999;
    let num = (offset % 999) + 1;

    if letter_idx >= 26 {
        return Err("se alcanzó el límite máximo de migraciones (Z999)".into());
    }

    let letter = (b'A' + letter_idx as u8) as char;
    Ok(format!("{letter}{num:03}"))
}