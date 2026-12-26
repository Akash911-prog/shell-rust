#[cfg(windows)]
use std::path::Path;
use std::{env, fs, path::PathBuf};

use crate::errors::ShellError;

pub fn find_path_executables() -> Result<Vec<PathBuf>, ShellError> {
    let path_var = env::var_os("PATH").ok_or(ShellError::PathNotSet)?;

    let executables = env::split_paths(&path_var)
        .filter_map(|dir| fs::read_dir(dir).ok()) // skip missing/unreadable dirs
        .flat_map(|entries| entries.flatten()) // skip bad entries
        .map(|entry| entry.path())
        .filter(|path| is_executable(path))
        .collect();

    Ok(executables)
}

#[cfg(windows)]
fn is_executable(path: &Path) -> bool {
    let pathext = std::env::var("PATHEXT")
        .unwrap_or(".COM;.EXE;.BAT;.CMD;.VBS;.VBE;.JS;.JSE;.WSF;.WSH;.MSC".into());

    path.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| {
                pathext
                    .split(';')
                    .any(|p| p.trim_start_matches('.').eq_ignore_ascii_case(ext))
            })
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
