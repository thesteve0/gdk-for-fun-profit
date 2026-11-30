//! Evaluation changes only the learner-record path, not D4's storage behavior.
use anyhow::{ensure, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(crate) fn record_path() -> Result<PathBuf> {
    match std::env::var("EVALUATION_STORAGE") {
        Ok(name) => isolated_path(Path::new(env!("CARGO_MANIFEST_DIR")), &name),
        Err(std::env::VarError::NotPresent) => Ok(crate::d4::memory::default_path()),
        Err(error) => Err(error.into()),
    }
}

fn isolated_path(root: &Path, name: &str) -> Result<PathBuf> {
    ensure!(
        !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')),
        "EVALUATION_STORAGE must be a nonempty name using letters, digits, hyphens or underscores"
    );
    let sessions = root.join(".evaluation/sessions");
    fs::create_dir_all(&sessions)?;
    let directory = sessions.join(name);
    // Reusing a name would mix test conditions and prior learning.
    fs::create_dir(&directory)?;
    Ok(directory.join("learner-record.md"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::d4::tests::Fixture;

    #[test]
    fn evaluation_storage_is_fresh_and_never_falls_back_to_normal_memory() -> Result<()> {
        let fixture = Fixture::new(Some("normal record unchanged"));
        let root = fixture.path.parent().unwrap();
        let record = isolated_path(root, "calculation-r1")?;
        assert_eq!(
            record,
            root.join(".evaluation/sessions/calculation-r1/learner-record.md")
        );
        assert!(!record.exists());
        assert!(isolated_path(root, "calculation-r1").is_err());
        assert_eq!(
            fs::read_to_string(&fixture.path)?,
            "normal record unchanged"
        );
        Ok(())
    }

    #[test]
    fn invalid_evaluation_names_cannot_escape_the_test_directory() {
        let fixture = Fixture::new(None);
        let root = fixture.path.parent().unwrap();
        for name in [
            "",
            "../learner-record.md",
            "/tmp/record",
            "a/b",
            "a b",
            "🦆",
        ] {
            assert!(isolated_path(root, name).is_err());
        }
        assert!(!root.join(".evaluation").exists());
    }
}
