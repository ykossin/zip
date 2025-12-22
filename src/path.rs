//! Path manipulation utilities

use std::{
    ffi::OsStr,
    path::{Component, Path},
};

/// Simplify a path by removing the prefix and parent directories and only return normal components
pub(crate) fn simplified_components(input: &Path) -> Option<Vec<&OsStr>> {
    let mut out = Vec::new();
    for component in input.components() {
        match component {
            Component::Prefix(_) | Component::RootDir => return None,
            Component::ParentDir => {
                out.pop()?;
            }
            Component::Normal(_) => out.push(component.as_os_str()),
            Component::CurDir => (),
        }
    }
    Some(out)
}

/// Check if a path is safe (doesn't contain path traversal attempts)
pub(crate) fn is_safe_path(path: &Path) -> bool {
    simplified_components(path).is_some()
}

/// Normalize a path by removing redundant components
pub(crate) fn normalize_path(path: &Path) -> Option<String> {
    let components = simplified_components(path)?;
    if components.is_empty() {
        return Some(String::new());
    }
    let mut result = components[0].to_string_lossy().to_string();
    for component in components.iter().skip(1) {
        result.push('/');
        result.push_str(&component.to_string_lossy());
    }
    Some(result)
}

