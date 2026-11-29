// Copyright (C) 2026 Zac Sweers
// SPDX-License-Identifier: Apache-2.0
//! Rust formatting through `rustfmt` on stdin.
//!
//! `cargo fmt` and `rustfmt <file>` also format out-of-line child modules, so
//! they can rewrite files outside kempt's selection. Formatting each file's
//! contents on stdin touches only that file. To match `cargo fmt`, kempt
//! passes the edition of the package that owns the file and runs rustfmt from
//! the file's directory, where it finds the same `rustfmt.toml`.

use crate::process_output::Capture;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Result of formatting one file.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The formatted contents, which may equal the input.
    Formatted(Vec<u8>),
    /// rustfmt rejected the file, usually because of a syntax error.
    Failed(String),
}

/// Formats files and caches parsed `Cargo.toml` files for one run.
pub struct Rustfmt<'a> {
    repo_root: &'a Path,
    capture: &'a Capture,
    manifests: HashMap<PathBuf, Option<toml::Table>>,
}

impl<'a> Rustfmt<'a> {
    pub fn new(repo_root: &'a Path, capture: &'a Capture) -> Self {
        Self {
            repo_root,
            capture,
            manifests: HashMap::new(),
        }
    }

    /// Format `contents` of the repo-relative file `rel`.
    pub fn format(&mut self, rel: &Path, contents: &[u8]) -> Result<Outcome> {
        let abs = self.repo_root.join(rel);
        let directory = abs.parent().unwrap_or(self.repo_root);
        let mut command = Command::new("rustfmt");
        if let Some(edition) = self.edition(directory)? {
            command.args(["--edition", &edition]);
        }
        let mut child = command
            .current_dir(directory)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("spawn rustfmt failed")?;
        // rustfmt reads all of stdin before it writes, so this cannot block.
        // Dropping stdin closes it.
        let write_result = child
            .stdin
            .take()
            .expect("stdin is piped")
            .write_all(contents);
        let output = child.wait_with_output().context("wait for rustfmt")?;
        self.capture.record("rustfmt", &output, false, false);
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let diagnostic = stderr.trim().replace("<stdin>", &rel.display().to_string());
            return Ok(Outcome::Failed(if diagnostic.is_empty() {
                format!(
                    "rustfmt failed for {} (exit {})",
                    rel.display(),
                    output.status.code().unwrap_or(-1)
                )
            } else {
                diagnostic
            }));
        }
        write_result.with_context(|| format!("write {} to rustfmt", rel.display()))?;
        Ok(Outcome::Formatted(output.stdout))
    }

    /// Edition of the package whose `Cargo.toml` is closest above `directory`,
    /// like `cargo fmt` uses. `None` when no package is found inside the repo.
    fn edition(&mut self, directory: &Path) -> Result<Option<String>> {
        let repo_root = self.repo_root;
        for dir in directory
            .ancestors()
            .take_while(|dir| dir.starts_with(repo_root))
        {
            let Some(manifest) = self.manifest(dir)? else {
                continue;
            };
            // A virtual workspace manifest owns no files.
            let Some(package) = manifest.get("package") else {
                continue;
            };
            let edition = package.get("edition").cloned();
            return match edition {
                // Cargo's default when a package omits the edition.
                None => Ok(Some("2015".into())),
                Some(toml::Value::String(edition)) => Ok(Some(edition.clone())),
                Some(toml::Value::Table(edition))
                    if edition.get("workspace") == Some(&toml::Value::Boolean(true)) =>
                {
                    self.workspace_edition(dir).map(Some)
                }
                Some(_) => bail!(
                    "unsupported `package.edition` in {}",
                    manifest_path(dir).display()
                ),
            };
        }
        Ok(None)
    }

    /// `workspace.package.edition` from the closest workspace root at or
    /// above `package_dir`.
    fn workspace_edition(&mut self, package_dir: &Path) -> Result<String> {
        for dir in package_dir.ancestors() {
            let Some(workspace) = self
                .manifest(dir)?
                .and_then(|manifest| manifest.get("workspace"))
            else {
                continue;
            };
            return workspace
                .get("package")
                .and_then(|package| package.get("edition"))
                .and_then(|edition| edition.as_str())
                .map(String::from)
                .ok_or_else(|| {
                    anyhow!(
                        "{} does not set `workspace.package.edition`",
                        manifest_path(dir).display()
                    )
                });
        }
        bail!(
            "no workspace root found for {}",
            manifest_path(package_dir).display()
        )
    }

    /// The parsed `Cargo.toml` in `dir`, if there is one.
    fn manifest(&mut self, dir: &Path) -> Result<Option<&toml::Table>> {
        if !self.manifests.contains_key(dir) {
            let path = manifest_path(dir);
            let manifest = if path.is_file() {
                let contents = std::fs::read_to_string(&path)
                    .with_context(|| format!("read {}", path.display()))?;
                Some(
                    toml::from_str(&contents)
                        .with_context(|| format!("parse {}", path.display()))?,
                )
            } else {
                None
            };
            self.manifests.insert(dir.to_path_buf(), manifest);
        }
        Ok(self.manifests[dir].as_ref())
    }
}

fn manifest_path(dir: &Path) -> PathBuf {
    dir.join("Cargo.toml")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, rel: &str, body: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }

    fn edition_of(root: &Path, rel: &str) -> Result<Option<String>> {
        let capture = Capture::default();
        let mut rustfmt = Rustfmt::new(root, &capture);
        rustfmt.edition(root.join(rel).parent().unwrap())
    }

    #[test]
    fn edition_comes_from_the_closest_package() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(
            root,
            "Cargo.toml",
            "[package]\nname = \"a\"\nedition = \"2018\"\n",
        );
        write(
            root,
            "inner/Cargo.toml",
            "[package]\nname = \"b\"\nedition = \"2021\"\n",
        );

        assert_eq!(
            edition_of(root, "src/lib.rs").unwrap().as_deref(),
            Some("2018")
        );
        assert_eq!(
            edition_of(root, "inner/src/lib.rs").unwrap().as_deref(),
            Some("2021")
        );
    }

    #[test]
    fn edition_follows_workspace_inheritance() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(
            root,
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/a\"]\n\n[workspace.package]\nedition = \"2021\"\n",
        );
        write(
            root,
            "crates/a/Cargo.toml",
            "[package]\nname = \"a\"\nedition.workspace = true\n",
        );

        assert_eq!(
            edition_of(root, "crates/a/src/lib.rs").unwrap().as_deref(),
            Some("2021")
        );
    }

    #[test]
    fn edition_defaults_like_cargo_and_is_absent_outside_packages() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "pkg/Cargo.toml", "[package]\nname = \"a\"\n");

        assert_eq!(
            edition_of(root, "pkg/src/lib.rs").unwrap().as_deref(),
            Some("2015")
        );
        assert_eq!(edition_of(root, "scripts/x.rs").unwrap(), None);
    }

    #[test]
    fn failures_name_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(
            root,
            "Cargo.toml",
            "[package]\nname = \"a\"\nedition = \"2021\"\n",
        );
        write(root, "src/lib.rs", "");
        let capture = Capture::default();
        let mut rustfmt = Rustfmt::new(root, &capture);

        let Outcome::Failed(diagnostic) = rustfmt
            .format(Path::new("src/lib.rs"), b"fn a( {}\n")
            .unwrap()
        else {
            panic!("expected a syntax error");
        };

        assert!(diagnostic.contains("src/lib.rs"), "got: {diagnostic}");
        assert!(!diagnostic.contains("<stdin>"), "got: {diagnostic}");
    }
}
