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
        if !file_type(legacy)?.is_some_and(|kind| kind.is_dir()) {
            return Ok(());
        }
        fs::create_dir_all(current)?;
    }

    let mut complete = true;
    for name in [PRIORITIES, DDC_AUDIO] {
        let result = if marker.is_some() {
            finish_staged(&migration.join(name), &current.join(name))
        } else {
            copy_missing(legacy, current, name)
        };
        if let Err(error) = result {
            eprintln!("Could not migrate {name}: {error}");
            complete = false;
        }
    }
    if complete && marker.is_none() {
        fs::create_dir_all(migration)?;
    }
    Ok(())
}

fn copy_missing(legacy: &Path, current: &Path, name: &str) -> io::Result<()> {
    let source = legacy.join(name);
    let target = current.join(name);
    if file_type(&target)?.is_some() || file_type(&source)?.is_none() {
        return Ok(());
    }
    if !fs::metadata(&source)?.is_file() {
        return Err(io::Error::other("legacy setting is not a regular file"));
    }
    let mut copy = tempfile::NamedTempFile::new_in(current)?;
    io::copy(&mut fs::File::open(source)?, copy.as_file_mut())?;
    publish(copy.path(), &target)
}

// Older versions left unpublished copies inside the marker after an interrupted launch.
fn finish_staged(staged: &Path, target: &Path) -> io::Result<()> {
    if file_type(staged)?.is_some() {
        publish(staged, target)?;
        fs::remove_file(staged)?;
    }
    Ok(())
}

fn publish(copy: &Path, target: &Path) -> io::Result<()> {
    match fs::hard_link(copy, target) {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(()),
        result => result,
    }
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
    fn existing_target_is_preserved_while_missing_settings_migrate() {
        let support = tempfile::tempdir().unwrap();
        previous_install(support.path());
        let current = support.path().join("Patchbay");
        fs::create_dir(&current).unwrap();
        fs::write(current.join(PRIORITIES), b"current").unwrap();
        prepare(support.path());
        assert_eq!(fs::read(current.join(PRIORITIES)).unwrap(), b"current");
        assert_eq!(fs::read(current.join(DDC_AUDIO)).unwrap(), b"old levels");
        assert!(current.join(MIGRATION).is_dir());
    }

    #[test]
    fn unreadable_setting_is_retried_without_replacing_intervening_saves() {
        use std::os::unix::fs::PermissionsExt;

        for (blocked, readable) in [(DDC_AUDIO, PRIORITIES), (PRIORITIES, DDC_AUDIO)] {
            let support = tempfile::tempdir().unwrap();
            let legacy = previous_install(support.path());
            let source = legacy.join(blocked);
            let permissions = fs::metadata(&source).unwrap().permissions();
            fs::set_permissions(&source, fs::Permissions::from_mode(0)).unwrap();

            let current = prepare(support.path());
            assert_eq!(
                fs::read(current.join(readable)).unwrap(),
                fs::read(legacy.join(readable)).unwrap()
            );
            assert!(!current.join(blocked).exists());
            assert!(!current.join(MIGRATION).exists());

            fs::write(current.join(readable), b"saved by Patchbay").unwrap();
            fs::set_permissions(&source, permissions).unwrap();
            prepare(support.path());
            assert_eq!(
                fs::read(current.join(readable)).unwrap(),
                b"saved by Patchbay"
            );
            assert_eq!(
                fs::read(current.join(blocked)).unwrap(),
                fs::read(source).unwrap()
            );
            assert!(current.join(MIGRATION).is_dir());
        }
    }

    #[test]
    fn symlinked_setting_is_copied_as_an_independent_file() {
        let support = tempfile::tempdir().unwrap();
        let legacy = previous_install(support.path());
        let dotfile = support.path().join("managed-priorities");
        fs::rename(legacy.join(PRIORITIES), &dotfile).unwrap();
        std::os::unix::fs::symlink(&dotfile, legacy.join(PRIORITIES)).unwrap();
        let current = prepare(support.path());
        fs::remove_file(dotfile).unwrap();
        assert_eq!(
            fs::read(current.join(PRIORITIES)).unwrap(),
            b"old priorities"
        );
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
