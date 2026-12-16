//! Where VODKA-GTX keeps its saves, settings and shader caches, and the
//! Settings → Folders → Storage controls that measure and clear them.
//!
//! On Windows everything lives in one folder outside the install,
//! `%LOCALAPPDATA%\VODKA-GTX-Data` (`data` for saves and settings, `cache`
//! for shaders, pipelines and streaming), so removing or reinstalling the
//! launcher never loses it and a new install finds it again. The game uses
//! the same folder when started without the launcher (`larp-core`).
//!
//! Clearing only ever removes entries this module recognises: title folders
//! (`XXXXXXXX`), their saves, backups and `settings.ini`, `bindings.ini`, and
//! the cache's own subfolders. A data or cache folder pointed at somewhere
//! else (say, Documents) never loses unrelated files.

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;

use crate::config::Paths;

/// The persistent folder's name under `%LOCALAPPDATA%`. Keep in step with
/// `larp-core`'s default for the game run without the launcher.
pub const ROOT_NAME: &str = "VODKA-GTX-Data";

/// Shader translation and pipeline caches.
const SHADER_CACHES: &[&str] = &["shaders", "pipelines"];
/// The rest of the cache: DirectStorage and decoded images.
const OTHER_CACHES: &[&str] = &["dstorage", "images"];
const BINDINGS: &str = "bindings.ini";
const SETTINGS: &str = "settings.ini";
const BACKUP_PREFIX: &str = "saves-backup-";

/// `%LOCALAPPDATA%\VODKA-GTX-Data`, or none (Linux keeps its own layout).
pub fn root() -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    std::env::var_os("LOCALAPPDATA")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .map(|p| p.join(ROOT_NAME))
}

/// Moves the data and cache folders from the launcher's settings folder
/// (`base`, the old default) into the persistent [`root`]. A folder that
/// cannot be moved, or a target that already exists, keeps the old path, so
/// nothing is ever lost or merged. Returns whether `paths` changed.
pub fn migrate(paths: &mut Paths, base: &Path, root: &Path) -> bool {
    let mut changed = false;
    let old_data = paths.data_dir.clone();
    for (field, name) in [(&mut paths.data_dir, "data"), (&mut paths.cache_dir, "cache")] {
        let old = base.join(name);
        if *field != old {
            continue;
        }
        let target = root.join(name);
        if fs::symlink_metadata(&target).is_ok() {
            if !old.exists() && target.is_dir() {
                *field = target;
                changed = true;
            }
            continue;
        }
        if !old.exists() {
            *field = target;
            changed = true;
            continue;
        }
        if fs::create_dir_all(root).is_ok() && fs::rename(&old, &target).is_ok() {
            *field = target;
            changed = true;
        }
    }
    // A bindings file pinned inside the old data folder moves with it.
    if changed
        && paths.data_dir != old_data
        && let Ok(rest) = paths.bindings.strip_prefix(&old_data)
    {
        paths.bindings = paths.data_dir.join(rest);
    }
    changed
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Part {
    Shaders,
    Cache,
    Saves,
    Backups,
    Settings,
    All,
}

impl Part {
    pub fn parse(id: &str) -> Result<Self> {
        Ok(match id {
            "shaders" => Part::Shaders,
            "cache" => Part::Cache,
            "saves" => Part::Saves,
            "backups" => Part::Backups,
            "settings" => Part::Settings,
            "all" => Part::All,
            _ => bail!("Unknown storage part {id}"),
        })
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub part: Part,
    pub bytes: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    /// The persistent folder, when both data and cache are inside it.
    pub root: Option<PathBuf>,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub parts: Vec<Usage>,
    pub total: u64,
}

/// The entries that make up `part`, as they exist now.
fn entries(paths: &Paths, part: Part) -> Result<Vec<PathBuf>> {
    let data = checked(&paths.data_dir, "data")?;
    let cache = checked(&paths.cache_dir, "cache")?;
    let titles = || titles(data);
    let mut out = Vec::new();
    let mut push = |p: PathBuf| {
        if fs::symlink_metadata(&p).is_ok() {
            out.push(p)
        }
    };
    match part {
        Part::Shaders => SHADER_CACHES.iter().for_each(|n| push(cache.join(n))),
        Part::Cache => OTHER_CACHES.iter().for_each(|n| push(cache.join(n))),
        Part::Saves => titles().into_iter().for_each(|t| push(t.join("saves"))),
        Part::Backups => {
            for title in titles() {
                for entry in fs::read_dir(&title).into_iter().flatten().flatten() {
                    if entry.file_name().to_string_lossy().starts_with(BACKUP_PREFIX) {
                        push(entry.path());
                    }
                }
            }
        }
        Part::Settings => {
            push(data.join(BINDINGS));
            titles().into_iter().for_each(|t| push(t.join(SETTINGS)));
        }
        Part::All => {
            SHADER_CACHES.iter().chain(OTHER_CACHES).for_each(|n| push(cache.join(n)));
            push(data.join(BINDINGS));
            titles().into_iter().for_each(push);
        }
    }
    Ok(out)
}

/// A data or cache folder the module may look into: absolute and not a
/// drive or a top-level folder (`C:\`, `C:\Users`).
fn checked<'a>(dir: &'a Path, what: &str) -> Result<&'a Path> {
    ensure!(dir.is_absolute(), "The {what} folder is not set.");
    ensure!(
        dir.components().count() > 3,
        "The {what} folder {} is too close to the drive root to manage here.",
        dir.display()
    );
    Ok(dir)
}

/// Title folders (`XXXXXXXX`, hexadecimal) in the data folder.
fn titles(data: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(data)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy();
            name.len() == 8
                && name.bytes().all(|b| b.is_ascii_hexdigit())
                && e.file_type().is_ok_and(|t| t.is_dir())
        })
        .map(|e| e.path())
        .collect();
    out.sort();
    out
}

/// Bytes under `path`, without following links or junctions.
fn size(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else { return 0 };
    if meta.is_symlink() || is_reparse_point(&meta) {
        return 0;
    }
    if meta.is_file() {
        return meta.len();
    }
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| size(&e.path()))
        .sum()
}

fn is_reparse_point(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        let _ = meta;
        false
    }
}

pub fn info(paths: &Paths) -> Result<Info> {
    let parts = [Part::Shaders, Part::Cache, Part::Saves, Part::Backups, Part::Settings]
        .into_iter()
        .map(|part| {
            let bytes = entries(paths, part)?.iter().map(|p| size(p)).sum();
            Ok(Usage { part, bytes })
        })
        .collect::<Result<Vec<_>>>()?;
    let total = entries(paths, Part::All)?.iter().map(|p| size(p)).sum();
    let root = root().filter(|r| paths.data_dir.starts_with(r) && paths.cache_dir.starts_with(r));
    Ok(Info { root, data_dir: paths.data_dir.clone(), cache_dir: paths.cache_dir.clone(), parts, total })
}

/// Deletes `part`, returning the bytes freed.
pub fn clear(paths: &Paths, part: Part) -> Result<u64> {
    let mut freed = 0;
    for path in entries(paths, part)? {
        let bytes = size(&path);
        let meta = fs::symlink_metadata(&path)?;
        if meta.is_dir() && !meta.is_symlink() && !is_reparse_point(&meta) {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path).or_else(|_| fs::remove_dir(&path))
        }
        .with_context(|| format!("Deleting {}", path.display()))?;
        freed += bytes;
    }
    Ok(freed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, bytes: usize) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![7u8; bytes]).unwrap();
    }

    fn layout(root: &Path) -> Paths {
        let data = root.join("data");
        let cache = root.join("cache");
        let title = data.join("7952987A");
        write(&title.join("saves/slot/0"), 10);
        write(&title.join("saves-backup-v1-123/saves/0"), 20);
        write(&title.join(SETTINGS), 30);
        write(&title.join("storage/x"), 40);
        write(&data.join(BINDINGS), 50);
        write(&data.join("notes.txt"), 60);
        write(&cache.join("shaders/a"), 100);
        write(&cache.join("pipelines/b"), 200);
        write(&cache.join("dstorage/c"), 300);
        write(&cache.join("images/d"), 400);
        write(&cache.join("unrelated/e"), 500);
        Paths { data_dir: data, cache_dir: cache, ..Paths::default() }
    }

    fn deep() -> tempfile::TempDir {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(temp.path().join("a/b/c")).unwrap();
        temp
    }

    #[test]
    fn parts_are_measured_and_cleared_one_at_a_time() {
        let temp = deep();
        let root = temp.path().join("a/b/c");
        let paths = layout(&root);
        let bytes = |info: &Info, part| info.parts.iter().find(|u| u.part == part).unwrap().bytes;
        let info = info(&paths).unwrap();
        assert_eq!(bytes(&info, Part::Shaders), 300);
        assert_eq!(bytes(&info, Part::Cache), 700);
        assert_eq!(bytes(&info, Part::Saves), 10);
        assert_eq!(bytes(&info, Part::Backups), 20);
        assert_eq!(bytes(&info, Part::Settings), 80);
        assert_eq!(info.total, 10 + 20 + 30 + 40 + 50 + 300 + 700);

        assert_eq!(clear(&paths, Part::Shaders).unwrap(), 300);
        assert!(!paths.cache_dir.join("shaders").exists() && paths.cache_dir.join("dstorage").exists());
        assert_eq!(clear(&paths, Part::Saves).unwrap(), 10);
        let title = paths.data_dir.join("7952987A");
        assert!(!title.join("saves").exists() && title.join("saves-backup-v1-123").exists());
        assert!(title.join(SETTINGS).exists());
        assert_eq!(clear(&paths, Part::Saves).unwrap(), 0);
    }

    #[test]
    fn clearing_everything_keeps_files_it_does_not_recognise() {
        let temp = deep();
        let paths = layout(&temp.path().join("a/b/c"));
        clear(&paths, Part::All).unwrap();
        assert!(!paths.data_dir.join("7952987A").exists());
        assert!(!paths.data_dir.join(BINDINGS).exists());
        for name in SHADER_CACHES.iter().chain(OTHER_CACHES) {
            assert!(!paths.cache_dir.join(name).exists());
        }
        assert!(paths.data_dir.join("notes.txt").exists());
        assert!(paths.cache_dir.join("unrelated/e").exists());
        assert_eq!(info(&paths).unwrap().total, 0);
    }

    #[test]
    fn folders_near_the_drive_root_are_refused() {
        let paths = Paths {
            data_dir: PathBuf::from(if cfg!(windows) { r"C:\Users" } else { "/home" }),
            cache_dir: PathBuf::from(if cfg!(windows) { r"C:\Users" } else { "/home" }),
            ..Paths::default()
        };
        assert!(info(&paths).is_err());
        assert!(clear(&paths, Part::All).is_err());
        assert!(clear(&Paths::default(), Part::Saves).is_err());
        assert!(Part::parse("everything").is_err());
    }

    #[test]
    fn migration_moves_the_old_folders_and_never_merges() {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().join("roaming");
        let root = temp.path().join(ROOT_NAME);
        write(&base.join("data/7952987A/saves/0"), 5);
        write(&base.join("cache/shaders/a"), 5);
        let mut paths = Paths {
            data_dir: base.join("data"),
            cache_dir: base.join("cache"),
            bindings: base.join("data").join(BINDINGS),
            ..Paths::default()
        };
        assert!(migrate(&mut paths, &base, &root));
        assert_eq!(paths.data_dir, root.join("data"));
        assert_eq!(paths.cache_dir, root.join("cache"));
        assert_eq!(paths.bindings, root.join("data").join(BINDINGS));
        assert!(root.join("data/7952987A/saves/0").is_file() && !base.join("data").exists());
        assert!(!migrate(&mut paths, &base, &root));

        // A target that already exists is never merged into: the old folder stays in use.
        let base2 = temp.path().join("other");
        write(&base2.join("data/x"), 1);
        let mut other = Paths { data_dir: base2.join("data"), ..Paths::default() };
        assert!(!migrate(&mut other, &base2, &root));
        assert_eq!(other.data_dir, base2.join("data"));

        // Custom folders are left alone.
        let mut custom = Paths { data_dir: temp.path().join("mine"), ..Paths::default() };
        assert!(!migrate(&mut custom, &base, &root));
    }
}
