use std::{
    error::Error,
    fs, io,
    path::{absolute, Component, Path, PathBuf},
};

use fstools_dvdbnd::{DvdBnd, DvdBndEntryError};

/// Extract the files with exactly the given archive paths, unmodified. Nothing is written unless
/// all of them exist.
pub fn get(dvd_bnd: &DvdBnd, paths: &[String], output_path: &Path) -> Result<(), Box<dyn Error>> {
    let mut files = Vec::new();
    let mut missing = Vec::new();

    for path in paths {
        let path = normalize(path)?;
        match dvd_bnd.open(&path) {
            Ok(reader) => {
                files.push((
                    output_path.join(path.split('/').collect::<PathBuf>()),
                    reader,
                ));
            }
            Err(DvdBndEntryError::NotFound) => missing.push(path),
            Err(e) => return Err(format!("/{path}: {e}").into()),
        }
    }

    if !missing.is_empty() {
        return Err(format!("not found in the game archives: /{}", missing.join(", /")).into());
    }

    for (target, reader) in files {
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&target, reader.data())?;
        println!("{}", target.display());
    }

    Ok(())
}

/// Archive paths are lowercase and separated by `/`. Returned without the leading separator.
fn normalize(path: &str) -> Result<String, String> {
    let normalized = path.replace('\\', "/").to_ascii_lowercase();
    let normalized = normalized.strip_prefix('/').unwrap_or(&normalized);

    if normalized
        .split('/')
        .any(|part| matches!(part, "" | "." | "..") || part.contains(':'))
    {
        return Err(format!("invalid archive path: {path}"));
    }

    Ok(normalized.to_owned())
}

/// Fail if `output_path` is inside the game installation.
pub fn ensure_outside_game(game_path: &Path, output_path: &Path) -> Result<(), Box<dyn Error>> {
    let game = game_path.canonicalize()?;
    // The archives are in the `Game` folder of the installation.
    let root = match game.parent() {
        Some(parent) if game.ends_with("Game") => parent,
        _ => &game,
    };

    if resolve(output_path)?.starts_with(root) {
        return Err(format!(
            "refusing to write into the game folder: {}",
            output_path.display()
        )
        .into());
    }

    Ok(())
}

/// Resolve links in the part of `path` that already exists.
fn resolve(path: &Path) -> io::Result<PathBuf> {
    let path = absolute(path)?;
    for existing in path.ancestors() {
        if existing.try_exists()? {
            let rest = path.strip_prefix(existing).map_err(io::Error::other)?;
            let mut resolved = existing.canonicalize()?;
            for part in rest.components() {
                match part {
                    Component::ParentDir => {
                        resolved.pop();
                    }
                    part => resolved.push(part),
                }
            }
            return Ok(resolved);
        }
    }
    Ok(path)
}
