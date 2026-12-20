//! Favourite folders: marked with "Add to favorites" in a folder's context menu and shown as
//! starred rows at the top of the sidebar. The list is kept in the settings (`favorite_folders`)
//! and follows a folder when it is renamed, moved or deleted, as the pins do.

use std::path::{Path, PathBuf};

use gpui_kit::*;

/// The favourite folders, in the order they were added.
pub fn list(cx: &App) -> Vec<PathBuf> {
    cx.try_global::<crate::settings::Settings>().map(|s| s.favorite_folders.clone()).unwrap_or_default()
}

/// Windows' names ignore case and a folder may be told with a trailing backslash: compare the
/// two as the same place then.
fn same(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| p.to_string_lossy().trim_end_matches(['\\', '/']).to_ascii_lowercase();
    norm(a) == norm(b)
}

pub fn is_favorite(path: &Path, cx: &App) -> bool {
    list(cx).iter().any(|p| same(p, path))
}

/// Adds the folder to the favourites, or takes it out when it is one already. Returns whether
/// it is a favourite now.
pub fn toggle(path: &Path, cx: &mut App) -> bool {
    let mut now = false;
    let p = path.to_path_buf();
    crate::settings::update(cx, |s| {
        if let Some(i) = s.favorite_folders.iter().position(|f| same(f, &p)) {
            s.favorite_folders.remove(i);
            now = false;
        } else {
            s.favorite_folders.push(p.clone());
            now = true;
        }
    });
    now
}

/// After `from` was deleted (`to` None) or renamed/moved to `to`: a favourite on it or inside
/// it goes, or follows it.
pub fn follow(cx: &mut App, from: &Path, to: Option<&Path>) {
    let cur = list(cx);
    if let Some(next) = crate::places::pins_after(&cur, from, to) {
        crate::settings::update(cx, move |s| s.favorite_folders = next);
    }
}

#[cfg(test)]
mod tests {
    use super::same;
    use std::path::Path;

    #[test]
    fn the_same_folder_is_recognised_whatever_its_case_or_trailing_backslash() {
        assert!(same(Path::new(r"D:\Projets\Client"), Path::new(r"d:\projets\client")));
        assert!(same(Path::new(r"D:\Projets\Client\"), Path::new(r"D:\Projets\Client")));
        assert!(!same(Path::new(r"D:\Projets\Client"), Path::new(r"D:\Projets\Client2")));
    }
}
