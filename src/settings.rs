use std::{
    env, fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};

pub const PRIORITIES: &str = "priorities.json";
pub const DDC_AUDIO: &str = "ddc-audio.json";
const LEGACY: &str = "Audio Switcher";
const MIGRATION: &str = ".settings-migration";

pub fn directory() -> Result<PathBuf, String> {
    let home = env::var_os("HOME")
        .ok_or_else(|| "Could not locate the home directory for audio priorities".to_owned())?;
    Ok(prepare(
        &PathBuf::from(home).join("Library/Application Support"),
    ))
}

fn prepare(support: &Path) -> PathBuf {
    let current = support.join("Patchbay");
    if let Err(error) = migrate(&support.join(LEGACY), &current) {
        eprintln!("Could not migrate Patchbay settings: {error}");
    }
    current
}

fn file_type(path: &Path) -> io::Result<Option<fs::FileType>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata.file_type())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn migrate(legacy: &Path, current: &Path) -> io::Result<()> {
    if file_type(current)?.is_some_and(|kind| !kind.is_dir()) {
        return Err(io::Error::other("settings path is not a directory"));
    }
    let migration = current.join(MIGRATION);
    let marker = file_type(&migration)?;
    if marker.is_some_and(|kind| !kind.is_dir()) {
        return Err(io::Error::other("migration path is not a directory"));
    }
    if marker.is_none() {
        for name in [PRIORITIES, DDC_AUDIO] {
            if file_type(&current.join(name))?.is_some() {
                return Ok(());
            }
        }
        if !file_type(legacy)?.is_some_and(|kind| kind.is_dir()) {
            return Ok(());
        }
        fs::create_dir_all(current)?;
        let staging = tempfile::tempdir_in(current)?;
        for name in [PRIORITIES, DDC_AUDIO] {
            let source = legacy.join(name);
            if file_type(&source)?.is_some_and(|kind| kind.is_file()) {
                fs::copy(source, staging.path().join(name))?;
            }
        }
        fs::rename(staging.path(), &migration)?;
    }

    // Publish complete copies without overwriting settings, even after an interrupted launch.
    // The empty migration directory records completion if the user later deletes both files.
    for name in [PRIORITIES, DDC_AUDIO] {
        let staged = migration.join(name);
        match fs::hard_link(&staged, current.join(name)) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
        fs::remove_file(staged)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn previous_install(support: &Path) -> PathBuf {
        let legacy = support.join(LEGACY);
        fs::create_dir(&legacy).unwrap();
        fs::write(legacy.join(PRIORITIES), b"old priorities").unwrap();
        fs::write(legacy.join(DDC_AUDIO), b"old levels").unwrap();
        legacy
    }

    #[test]
    fn upgrade_copies_only_known_files_and_keeps_the_originals_independent() {
        let support = tempfile::tempdir().unwrap();
        let legacy = previous_install(support.path());
        fs::write(legacy.join("unrelated"), b"other").unwrap();
        let current = prepare(support.path());
        assert_eq!(current, support.path().join("Patchbay"));
        assert_eq!(
            fs::read(current.join(PRIORITIES)).unwrap(),
            b"old priorities"
        );
        assert_eq!(fs::read(current.join(DDC_AUDIO)).unwrap(), b"old levels");
        assert!(!current.join("unrelated").exists());
        fs::write(current.join(PRIORITIES), b"new priorities").unwrap();
        fs::remove_file(current.join(DDC_AUDIO)).unwrap();
        prepare(support.path());
        assert!(!current.join(DDC_AUDIO).exists());
        fs::remove_file(current.join(PRIORITIES)).unwrap();
        prepare(support.path());
        assert!(!current.join(PRIORITIES).exists());
        assert!(!current.join(DDC_AUDIO).exists());
        assert_eq!(
            fs::read(legacy.join(PRIORITIES)).unwrap(),
            b"old priorities"
        );
        assert_eq!(fs::read(legacy.join(DDC_AUDIO)).unwrap(), b"old levels");
    }

    #[test]
    fn either_existing_setting_prevents_a_fresh_migration() {
        for existing in [PRIORITIES, DDC_AUDIO] {
            let support = tempfile::tempdir().unwrap();
            previous_install(support.path());
            let current = support.path().join("Patchbay");
            fs::create_dir(&current).unwrap();
            fs::write(current.join(existing), b"current").unwrap();
            prepare(support.path());
            assert_eq!(fs::read(current.join(existing)).unwrap(), b"current");
            assert_eq!(fs::read_dir(current).unwrap().count(), 1);
        }
    }

    #[test]
    fn interrupted_migration_finishes_without_replacing_settings() {
        let support = tempfile::tempdir().unwrap();
        previous_install(support.path());
        let current = support.path().join("Patchbay");
        fs::create_dir_all(current.join(MIGRATION)).unwrap();
        fs::write(current.join(MIGRATION).join(PRIORITIES), b"old priorities").unwrap();
        fs::write(current.join(MIGRATION).join(DDC_AUDIO), b"old levels").unwrap();
        fs::write(current.join(PRIORITIES), b"current").unwrap();
        prepare(support.path());
        assert_eq!(fs::read(current.join(PRIORITIES)).unwrap(), b"current");
        assert_eq!(fs::read(current.join(DDC_AUDIO)).unwrap(), b"old levels");
        assert_eq!(fs::read_dir(current.join(MIGRATION)).unwrap().count(), 0);
    }

    #[test]
    fn fresh_install_and_migration_error_still_return_the_settings_location() {
        let support = tempfile::tempdir().unwrap();
        let current = support.path().join("Patchbay");
        assert_eq!(prepare(support.path()), current);
        assert!(!current.exists());
        previous_install(support.path());
        fs::write(&current, b"occupied").unwrap();
        assert_eq!(prepare(support.path()), current);
        assert_eq!(fs::read(current).unwrap(), b"occupied");
    }
}
