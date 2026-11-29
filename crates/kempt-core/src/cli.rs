// Copyright (C) 2026 Zac Sweers
// SPDX-License-Identifier: Apache-2.0
use crate::commands::{CheckContext, FormatOutcome};
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::{Path, PathBuf};

#[derive(ValueEnum, Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Discovery {
    /// Use git to enumerate files (`git ls-files`). Default.
    #[default]
    Vcs,
    /// Walk the filesystem from the repo root. Ignore files (`.gitignore`)
    /// are not consulted. Use `[paths]` exclusions to filter results. The
    /// `.git/` directory is always pruned.
    Walk,
}

#[derive(Parser, Debug)]
#[command(
    name = "kempt",
    version,
    about = "Multi-language source formatter (Kotlin, Java, Rust, license headers, whitespace)"
)]
struct Cli {
    /// Path to config file. Defaults to `.kempt.toml` in the repo root.
    #[arg(long, global = true)]
    pub config: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// Format files (modifies in place). Pass `--dry-run` to preview without
    /// writing.
    Format(FormatArgs),
    /// Check formatting without modifying files. Exits non-zero if changes are needed.
    Check(CheckArgs),
    /// Write a starter .kempt.toml.
    Init(InitArgs),
    /// Install a pre-commit hook in this git repo.
    InstallHook(InstallHookArgs),
    /// Run as the pre-commit hook. Invoked by `.git/hooks/pre-commit`.
    Hook,
    /// Download/refresh formatter artifacts per config.
    Update,
    /// Bump tool versions in `.kempt.toml` to the latest upstream releases.
    Upgrade(UpgradeArgs),
    /// Copy formatter artifacts into the repo (default `config/bin`) so they
    /// can be checked in. Prints the config snippet to swap in afterward.
    Vendor(VendorArgs),
    /// Inspect or clean the formatter binary cache.
    #[command(subcommand)]
    Cache(CacheCmd),
}

#[derive(Args, Debug, Default)]
struct InitArgs {
    /// Also write config/license-header.txt and enable [license-header].
    #[arg(long)]
    pub license_header: bool,
}

#[derive(Args, Debug, Default)]
struct UpgradeArgs {
    /// Show what would change without modifying `.kempt.toml`.
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Args, Debug)]
struct VendorArgs {
    /// Directory to copy formatter artifacts into. Relative paths resolve
    /// against the repo root.
    #[arg(long, default_value = "config/bin")]
    pub dir: PathBuf,
}

#[derive(Subcommand, Debug)]
enum CacheCmd {
    /// List cached formatter artifacts.
    List,
    /// Remove cached artifacts not referenced by the current config.
    Prune(PruneArgs),
}

#[derive(Args, Debug, Default)]
struct PruneArgs {
    /// Remove every cached formatter artifact regardless of config.
    #[arg(long)]
    pub all: bool,
}

#[derive(Args, Debug, Default)]
struct FormatArgs {
    /// Explicitly target all tracked files. Same as the default behavior;
    /// the flag exists so suggestions can be unambiguous about scope.
    /// Incompatible with `--staged`, `--touched`, `--discovery=walk`, or
    /// explicit paths.
    #[arg(long)]
    pub all: bool,
    /// Operate on staged files (index) only.
    /// Incompatible with `--all`, `--touched`, `--discovery=walk`, or explicit
    /// paths.
    #[arg(long)]
    pub staged: bool,
    /// Operate on files changed on this branch since it diverged from the
    /// default branch, including committed, staged, unstaged, and untracked
    /// files. Use `--base` to override the detected default branch.
    #[arg(long)]
    pub touched: bool,
    /// Git ref to use as the comparison base for `--touched`.
    #[arg(long, value_name = "REF", requires = "touched")]
    pub base: Option<String>,
    /// Show what would change without modifying any files. Exits non-zero
    /// if changes are needed. Equivalent to `kempt check`.
    #[arg(long)]
    pub dry_run: bool,
    /// File discovery mode.
    #[arg(long, value_enum, default_value_t = Discovery::Vcs)]
    pub discovery: Discovery,
    /// Process explicitly targeted paths even when they match global or
    /// per-tool `paths.exclude`. Requires at least one positional target.
    #[arg(long, requires = "paths")]
    pub force: bool,
    /// Optional files, directories, or glob patterns to process. Directories
    /// are recursive and patterns are resolved relative to the current
    /// directory. When provided, scope flags are not allowed.
    #[arg(value_name = "PATH_OR_PATTERN")]
    pub paths: Vec<PathBuf>,
}

#[derive(Args, Debug, Default)]
struct CheckArgs {
    /// Explicitly target all tracked files. Same as the default behavior.
    /// Incompatible with `--staged`, `--touched`, `--discovery=walk`, or
    /// explicit paths.
    #[arg(long)]
    pub all: bool,
    /// Operate on staged files (index) only.
    /// Incompatible with `--all`, `--touched`, `--discovery=walk`, or explicit
    /// paths.
    #[arg(long)]
    pub staged: bool,
    /// Operate on files changed on this branch since it diverged from the
    /// default branch, including committed, staged, unstaged, and untracked
    /// files. Use `--base` to override the detected default branch.
    #[arg(long)]
    pub touched: bool,
    /// Git ref to use as the comparison base for `--touched`.
    #[arg(long, value_name = "REF", requires = "touched")]
    pub base: Option<String>,
    /// File discovery mode.
    #[arg(long, value_enum, default_value_t = Discovery::Vcs)]
    pub discovery: Discovery,
    /// Check explicitly targeted paths even when they match global or
    /// per-tool `paths.exclude`. Requires at least one positional target.
    #[arg(long, requires = "paths")]
    pub force: bool,
    /// Optional files, directories, or glob patterns to check. Directories
    /// are recursive and patterns are resolved relative to the current
    /// directory. When provided, scope flags are not allowed.
    #[arg(value_name = "PATH_OR_PATTERN")]
    pub paths: Vec<PathBuf>,
}

#[derive(Args, Debug, Default)]
struct InstallHookArgs {
    /// Overwrite an existing pre-commit hook.
    #[arg(long)]
    pub force: bool,
}

/// Result of parsing CLI arguments, including the executable name.
#[derive(Debug)]
pub enum ParseOutcome {
    Command(crate::commands::CommandRequest),
    Display { text: String, version: bool },
}

/// Argument errors use clap's status 2. Invalid scope combinations retain the
/// command's existing status 1 and error text.
#[derive(Debug)]
pub enum ParseError {
    Arguments(clap::Error),
    Request(anyhow::Error),
}

impl ParseError {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Arguments(error) => error.exit_code(),
            Self::Request(_) => 1,
        }
    }

    /// Explicitly print this error using the CLI's normal error presentation.
    pub fn print(&self) -> std::io::Result<()> {
        match self {
            Self::Arguments(error) => error.print(),
            Self::Request(error) => {
                use std::io::Write;
                writeln!(std::io::stderr().lock(), "kempt: {error:#}")
            }
        }
    }
}
impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Arguments(error) => write!(f, "{error}"),
            Self::Request(error) => write!(f, "{error:#}"),
        }
    }
}
impl std::error::Error for ParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Arguments(error) => Some(error),
            Self::Request(error) => Some(error.as_ref()),
        }
    }
}

/// Parse without printing or terminating the process. The first argument is
/// the program name. Help and version requests return displayable text.
pub fn parse_from<I, T>(args: I) -> Result<ParseOutcome, ParseError>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let parsed = match Cli::try_parse_from(args) {
        Ok(parsed) => parsed,
        Err(error) => {
            let version = error.kind() == clap::error::ErrorKind::DisplayVersion;
            if version || error.kind() == clap::error::ErrorKind::DisplayHelp {
                return Ok(ParseOutcome::Display {
                    text: error.to_string(),
                    version,
                });
            }
            return Err(ParseError::Arguments(error));
        }
    };
    to_request(parsed)
        .map(ParseOutcome::Command)
        .map_err(ParseError::Request)
}

fn to_request(parsed: Cli) -> anyhow::Result<crate::commands::CommandRequest> {
    use crate::commands as api;
    let command = match parsed.command {
        Cmd::Format(args) => api::Command::Format(api::FormatOptions {
            scope: file_scope(
                args.all,
                args.staged,
                args.touched,
                args.base,
                args.discovery,
                args.paths,
                args.force,
            )?,
            dry_run: args.dry_run,
        }),
        Cmd::Check(args) => api::Command::Check(api::CheckOptions {
            scope: file_scope(
                args.all,
                args.staged,
                args.touched,
                args.base,
                args.discovery,
                args.paths,
                args.force,
            )?,
        }),
        Cmd::Init(args) => api::Command::Init(api::InitOptions {
            license_header: args.license_header,
        }),
        Cmd::InstallHook(args) => {
            api::Command::InstallHook(api::InstallHookOptions { force: args.force })
        }
        Cmd::Hook => api::Command::Hook,
        Cmd::Update => api::Command::Update,
        Cmd::Upgrade(args) => api::Command::Upgrade(api::UpgradeOptions {
            dry_run: args.dry_run,
        }),
        Cmd::Vendor(args) => api::Command::Vendor(api::VendorOptions {
            directory: args.dir,
        }),
        Cmd::Cache(CacheCmd::List) => api::Command::CacheList,
        Cmd::Cache(CacheCmd::Prune(args)) => {
            api::Command::CachePrune(api::PruneOptions { all: args.all })
        }
    };
    Ok(api::CommandRequest {
        command,
        config: parsed.config,
    })
}

fn file_scope(
    all: bool,
    staged: bool,
    touched: bool,
    base: Option<String>,
    discovery: Discovery,
    targets: Vec<PathBuf>,
    force: bool,
) -> anyhow::Result<crate::commands::FileScope> {
    use crate::commands::FileScope;
    if !targets.is_empty() && (all || staged || touched || discovery == Discovery::Walk) {
        anyhow::bail!(
            "explicit paths are incompatible with --all, --staged, --touched, and --discovery=walk"
        );
    }
    for (enabled, conflicting, message) in [
        (all, staged, "--all is incompatible with --staged"),
        (
            all,
            discovery == Discovery::Walk,
            "--all is incompatible with --discovery=walk",
        ),
        (all, touched, "--all is incompatible with --touched"),
        (
            staged,
            discovery == Discovery::Walk,
            "--staged is incompatible with --discovery=walk",
        ),
        (staged, touched, "--staged is incompatible with --touched"),
        (
            touched,
            discovery == Discovery::Walk,
            "--touched is incompatible with --discovery=walk",
        ),
    ] {
        if enabled && conflicting {
            anyhow::bail!(message);
        }
    }
    Ok(if !targets.is_empty() {
        FileScope::Explicit { targets, force }
    } else if touched {
        FileScope::Touched { base }
    } else if discovery == Discovery::Walk {
        FileScope::Walk
    } else if staged {
        FileScope::Staged
    } else {
        FileScope::All
    })
}

/// Render a result to caller-owned writers. Execution itself remains quiet.
pub fn render(
    outcome: &crate::commands::CommandOutcome,
    stdout: &mut dyn std::io::Write,
    stderr: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    use crate::commands::CommandResult;
    render_process_output(&outcome.output, stdout, stderr)?;
    match &outcome.result {
        CommandResult::Format {
            report,
            context,
            check,
        } => {
            if *check {
                render_check(report, context.clone(), stdout, stderr)?;
            } else if report.changed.is_empty() {
                writeln!(stdout, "kempt: nothing to do")?;
            } else {
                writeln!(stdout, "kempt: changed {} file(s)", report.changed.len())?;
                for path in &report.changed {
                    writeln!(stdout, "  {}", path.display())?;
                }
            }
        }
        CommandResult::Hook { report } => {
            if report.check_failed {
                render_check(report, crate::commands::CheckContext::Hook, stdout, stderr)?;
            } else if !report.changed.is_empty() {
                writeln!(stdout, "kempt: re-staged {} file(s)", report.changed.len())?;
            }
        }
        CommandResult::Init { created } => {
            if created.is_empty() {
                writeln!(stdout, "kempt: nothing to do (config already exists)")?;
            } else {
                for path in created {
                    writeln!(stdout, "created {}", path.display())?;
                }
            }
        }
        CommandResult::InstallHook { path } => writeln!(stdout, "installed {}", path.display())?,
        CommandResult::Update { cache_root } => writeln!(
            stdout,
            "kempt: cache up to date at {}",
            cache_root.display()
        )?,
        CommandResult::CacheList {
            cache_root,
            entries,
        } => {
            if entries.is_empty() {
                writeln!(stdout, "kempt: cache is empty ({})", cache_root.display())?;
            } else {
                writeln!(stdout, "{}:", cache_root.display())?;
                for entry in entries {
                    let name = entry
                        .path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or("?");
                    writeln!(stdout, "  {name:<32} {}", human_bytes(entry.size))?;
                }
            }
        }
        CommandResult::CachePrune { removed } => {
            if removed.is_empty() {
                writeln!(stdout, "kempt: nothing to prune")?;
            } else {
                writeln!(stdout, "removed {} file(s):", removed.len())?;
                for path in removed {
                    writeln!(stdout, "  {}", path.display())?;
                }
            }
        }
        CommandResult::Vendor { report } => {
            if report.entries.is_empty() && report.skipped.is_empty() {
                writeln!(
                    stdout,
                    "kempt: nothing to vendor (no downloadable formatters in config)"
                )?;
            }
            for skipped in &report.skipped {
                writeln!(
                    stdout,
                    "kempt: [{skipped}] already uses `path = ...`, skipping"
                )?;
            }
            if !report.entries.is_empty() {
                writeln!(stdout, "vendored {} artifact(s):", report.entries.len())?;
                for entry in &report.entries {
                    writeln!(
                        stdout,
                        "  {} {} -> {}",
                        entry.tool,
                        entry.version,
                        entry.dest.display()
                    )?;
                }
                writeln!(
                    stdout,
                    "\nupdate .kempt.toml to point at the vendored copies:"
                )?;
                for entry in &report.entries {
                    writeln!(
                        stdout,
                        "\n  [{}]\n  path = \"{}\"",
                        entry.tool,
                        entry.config_value.display()
                    )?;
                }
            }
        }
        CommandResult::Upgrade { report, dry_run } => {
            for skipped in &report.skipped {
                writeln!(stdout, "kempt: {skipped}")?;
            }
            for tool in &report.already_current {
                writeln!(stdout, "kempt: [{tool}] already on the latest version")?;
            }
            if report.changes.is_empty() {
                writeln!(stdout, "kempt: nothing to upgrade")?;
            } else {
                let verb = if *dry_run { "would update" } else { "updated" };
                writeln!(stdout, "kempt: {verb} {} tool(s):", report.changes.len())?;
                for change in &report.changes {
                    writeln!(
                        stdout,
                        "  [{}] {} -> {}",
                        change.tool, change.from, change.to
                    )?;
                }
                if *dry_run {
                    writeln!(stdout, "\nRe-run without --dry-run to apply.")?;
                } else {
                    writeln!(
                        stdout,
                        "\nRun `kempt update` to download the new version(s) into the cache."
                    )?;
                }
            }
        }
    }
    Ok(())
}

/// Render an operational failure, including output produced before it failed.
pub fn render_error(
    error: &crate::commands::RunError,
    stdout: &mut dyn std::io::Write,
    stderr: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    render_process_output(&error.output, stdout, stderr)?;
    for diagnostic in &error.diagnostics {
        write!(stderr, "{diagnostic}")?;
    }
    writeln!(stderr, "kempt: {error}")
}

fn render_process_output(
    output: &[crate::commands::ProcessOutput],
    stdout: &mut dyn std::io::Write,
    stderr: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    for process in output {
        if process.display_stdout {
            stdout.write_all(&process.stdout)?;
        }
        if process.display_stderr {
            stderr.write_all(&process.stderr)?;
        }
    }
    Ok(())
}

fn render_check(
    report: &crate::commands::FormatOutcome,
    context: crate::commands::CheckContext,
    stdout: &mut dyn std::io::Write,
    stderr: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    for path in &report.changed {
        writeln!(stdout, "{}", path.display())?;
    }
    if !report.parse_errors.is_empty() {
        writeln!(stderr, "{}", report.parse_errors)?;
    }
    let summary = render_check_summary(report, context);
    if !summary.is_empty() {
        writeln!(stderr)?;
        for line in summary {
            writeln!(stderr, "{line}")?;
        }
    }
    Ok(())
}

fn human_bytes(n: u64) -> String {
    const UNITS: &[&str] = &["B", "KiB", "MiB", "GiB"];
    let mut size = n as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{n} {}", UNITS[unit])
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
}

impl CheckContext {
    fn fix_command(&self) -> String {
        match self {
            Self::All => "kempt format --all".to_string(),
            Self::Staged | Self::Hook => "kempt format --staged".to_string(),
            Self::Touched { base: Some(base) } => {
                format!("kempt format --touched --base {}", shell_escape_arg(base))
            }
            Self::Touched { base: None } => "kempt format --touched".to_string(),
            Self::Walk => "kempt format --discovery=walk".to_string(),
            Self::Explicit => "kempt format".to_string(),
        }
    }

    fn allows_per_file_suggestion(&self) -> bool {
        // The hook's trailer is already multi-line and re-stages anyway;
        // per-file is awkward there. When the user already passed explicit
        // paths, they've got the file list.
        !matches!(self, Self::Hook | Self::Explicit)
    }
}

/// Threshold above which the per-file copy/paste line is suppressed.
/// Past this, "kempt format --all" is more practical anyway.
const MAX_PER_FILE_SUGGESTION: usize = 30;

fn shell_escape(p: &Path) -> String {
    let s = p.display().to_string();
    shell_escape_arg(&s)
}

fn shell_escape_arg(s: &str) -> String {
    let needs_quote = s.is_empty()
        || s.chars()
            .any(|c| c.is_whitespace() || matches!(c, '\'' | '"' | '\\' | '$' | '`' | '*' | '?'));
    if !needs_quote {
        return s.to_string();
    }
    // Single-quote, escape any embedded single quotes.
    let escaped = s.replace('\'', "'\\''");
    format!("'{escaped}'")
}

/// Build the actionable summary lines for a check-mode outcome. Returns
/// nothing when the outcome is clean (no changes, no parse errors).
fn render_check_summary(outcome: &FormatOutcome, ctx: CheckContext) -> Vec<String> {
    let mut lines = Vec::new();
    let n_changed = outcome.changed.len();
    let has_errors = outcome.has_parse_errors();
    if n_changed == 0 && !has_errors {
        return lines;
    }
    let cmd = ctx.fix_command();
    let (n_word, verb) = if n_changed == 1 {
        ("file", "needs")
    } else {
        ("files", "need")
    };

    if has_errors && n_changed > 0 {
        lines.push(format!(
            "kempt: {n_changed} {n_word} {verb} formatting; some have syntax errors."
        ));
        lines.push("  - Fix the syntax errors above".to_string());
        lines.push(format!("  - Run `{cmd}` to format the rest"));
    } else if has_errors {
        lines.push("kempt: syntax errors prevent formatting (see above).".to_string());
    } else if matches!(&ctx, CheckContext::Hook) {
        lines.push(format!(
            "kempt: {n_changed} staged {n_word} {verb} formatting."
        ));
        lines.push(format!(
            "Run `{cmd}` to format and re-stage, then commit again."
        ));
        lines.push("Or commit with `--no-verify` to bypass.".to_string());
    } else if matches!(&ctx, CheckContext::Explicit) {
        // The user already typed the file list; tell them to swap `check`
        // for `format`.
        lines.push(format!(
            "kempt: {n_changed} {n_word} {verb} formatting. Re-run with `format` instead of `check` to apply."
        ));
    } else {
        lines.push(format!(
            "kempt: {n_changed} {n_word} {verb} formatting. Run `{cmd}` to apply."
        ));
        if ctx.allows_per_file_suggestion() && n_changed <= MAX_PER_FILE_SUGGESTION {
            let escaped: Vec<String> = outcome.changed.iter().map(|p| shell_escape(p)).collect();
            lines.push("Or to format just these files:".to_string());
            lines.push(format!("  kempt format {}", escaped.join(" ")));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn force_requires_an_explicit_target() {
        assert!(Cli::try_parse_from(["kempt", "format", "--force"]).is_err());
        assert!(Cli::try_parse_from(["kempt", "check", "--force"]).is_err());
        assert!(Cli::try_parse_from(["kempt", "format", "--force", "src"]).is_ok());
        assert!(Cli::try_parse_from(["kempt", "check", "--force", "src"]).is_ok());
    }

    #[test]
    fn base_requires_touched_scope() {
        assert!(Cli::try_parse_from(["kempt", "format", "--base", "origin/main"]).is_err());
        assert!(Cli::try_parse_from(["kempt", "check", "--base", "origin/main"]).is_err());
        assert!(
            Cli::try_parse_from(["kempt", "format", "--touched", "--base", "origin/main"]).is_ok()
        );
        assert!(
            Cli::try_parse_from(["kempt", "check", "--touched", "--base", "origin/main"]).is_ok()
        );
    }

    #[test]
    fn human_bytes_scales_units() {
        assert_eq!(human_bytes(0), "0 B");
        assert_eq!(human_bytes(512), "512 B");
        assert_eq!(human_bytes(2048), "2.0 KiB");
        assert_eq!(human_bytes(5 * 1024 * 1024), "5.0 MiB");
        assert_eq!(human_bytes(3u64 * 1024 * 1024 * 1024), "3.0 GiB");
    }

    // --- check summary ---

    fn outcome_with(changed: &[&str], parse_errors: &str) -> FormatOutcome {
        let mut o = FormatOutcome::default();
        for p in changed {
            o.changed.insert(PathBuf::from(p));
        }
        o.parse_errors = parse_errors.to_string();
        o
    }

    #[test]
    fn check_summary_clean_outcome_returns_no_lines() {
        let out = FormatOutcome::default();
        let summary = render_check_summary(&out, CheckContext::All);
        assert!(summary.is_empty());
    }

    #[test]
    fn check_summary_files_only_suggests_kempt_format_all() {
        let out = outcome_with(&["a.kt", "b.kt"], "");
        let summary = render_check_summary(&out, CheckContext::All);
        assert!(
            summary[0].contains("2 files need formatting. Run `kempt format --all` to apply."),
            "got: {}",
            summary[0]
        );
    }

    #[test]
    fn check_summary_singular_pluralizes_correctly() {
        let out = outcome_with(&["only.kt"], "");
        let summary = render_check_summary(&out, CheckContext::All);
        assert!(summary[0].contains("1 file needs formatting"));
    }

    #[test]
    fn check_summary_staged_scope_suggests_staged_command() {
        let out = outcome_with(&["a.kt"], "");
        let summary = render_check_summary(&out, CheckContext::Staged);
        assert!(summary[0].contains("kempt format --staged"));
    }

    #[test]
    fn check_summary_touched_scope_preserves_explicit_base() {
        let out = outcome_with(&["a.kt"], "");
        let summary = render_check_summary(
            &out,
            CheckContext::Touched {
                base: Some("upstream/main".to_string()),
            },
        );
        assert!(summary[0].contains("kempt format --touched --base upstream/main"));
    }

    #[test]
    fn check_summary_touched_scope_shell_escapes_explicit_base() {
        let out = outcome_with(&["a.kt"], "");
        let summary = render_check_summary(
            &out,
            CheckContext::Touched {
                base: Some("refs/heads/topic$branch".to_string()),
            },
        );
        assert!(summary[0].contains("kempt format --touched --base 'refs/heads/topic$branch'"));
    }

    #[test]
    fn check_summary_walk_scope_suggests_walk_command() {
        let out = outcome_with(&["a.kt"], "");
        let summary = render_check_summary(&out, CheckContext::Walk);
        assert!(summary[0].contains("kempt format --discovery=walk"));
    }

    #[test]
    fn check_summary_hook_context_uses_multi_line_guidance() {
        let out = outcome_with(&["a.kt"], "");
        let summary = render_check_summary(&out, CheckContext::Hook);
        assert!(summary.iter().any(|l| l.contains("staged file")));
        assert!(summary.iter().any(|l| l.contains("kempt format --staged")));
        assert!(summary.iter().any(|l| l.contains("--no-verify")));
    }

    #[test]
    fn check_summary_parse_errors_only_describes_them() {
        let out = outcome_with(&[], "Bad.kt:3:11: error: Expecting ')'");
        let summary = render_check_summary(&out, CheckContext::All);
        assert_eq!(
            summary,
            vec!["kempt: syntax errors prevent formatting (see above).".to_string()]
        );
    }

    #[test]
    fn check_summary_mixed_failures_lists_both_steps() {
        let out = outcome_with(&["a.kt", "b.kt"], "Bad.kt:3:11: error: bad");
        let summary = render_check_summary(&out, CheckContext::All);
        assert!(summary[0].contains("2 files need formatting"));
        assert!(summary[0].contains("syntax errors"));
        assert!(summary.iter().any(|l| l.contains("Fix the syntax errors")));
        assert!(summary.iter().any(|l| l.contains("kempt format")));
    }

    #[test]
    fn check_summary_includes_per_file_command_when_under_threshold() {
        let out = outcome_with(&["src/Foo.kt", "src/Bar.kt"], "");
        let summary = render_check_summary(&out, CheckContext::All);
        // Path list is included as a copy/pasteable command.
        let joined = summary.join("\n");
        assert!(
            joined.contains("kempt format src/Bar.kt src/Foo.kt"),
            "expected per-file command, got:\n{joined}"
        );
        assert!(joined.contains("Or to format just these files:"));
    }

    #[test]
    fn check_summary_omits_per_file_command_above_threshold() {
        let many: Vec<String> = (0..MAX_PER_FILE_SUGGESTION + 1)
            .map(|i| format!("file_{i}.kt"))
            .collect();
        let refs: Vec<&str> = many.iter().map(String::as_str).collect();
        let out = outcome_with(&refs, "");
        let summary = render_check_summary(&out, CheckContext::All);
        let joined = summary.join("\n");
        assert!(
            !joined.contains("Or to format just these files"),
            "should suppress per-file command above threshold, got:\n{joined}"
        );
    }

    #[test]
    fn check_summary_hook_context_skips_per_file_suggestion() {
        let out = outcome_with(&["a.kt", "b.kt"], "");
        let summary = render_check_summary(&out, CheckContext::Hook);
        let joined = summary.join("\n");
        assert!(!joined.contains("Or to format just these files"));
    }

    #[test]
    fn check_summary_explicit_context_tells_user_to_swap_check_for_format() {
        let out = outcome_with(&["a.kt", "b.kt"], "");
        let summary = render_check_summary(&out, CheckContext::Explicit);
        let joined = summary.join("\n");
        assert!(joined.contains("Re-run with `format` instead of `check`"));
        assert!(
            !joined.contains("Or to format just these files"),
            "explicit context shouldn't list files back: {joined}"
        );
    }

    #[test]
    fn check_summary_quotes_paths_with_spaces() {
        let out = outcome_with(&["src/has space.kt", "src/Plain.kt"], "");
        let summary = render_check_summary(&out, CheckContext::All);
        let joined = summary.join("\n");
        assert!(joined.contains("'src/has space.kt'"));
        assert!(joined.contains(" src/Plain.kt"));
    }

    #[test]
    fn check_summary_does_not_print_paths_in_main_summary_line() {
        // The first line is the "N files need formatting" summary; that
        // line shouldn't include path text. A dedicated subsequent line
        // does, but only when allowed.
        let out = outcome_with(&["a/very/long/path/Foo.kt"], "");
        let summary = render_check_summary(&out, CheckContext::All);
        assert!(!summary[0].contains("Foo.kt"));
    }

    // --- shell_escape ---

    #[test]
    fn shell_escape_leaves_simple_paths_alone() {
        assert_eq!(shell_escape(Path::new("src/Foo.kt")), "src/Foo.kt");
        assert_eq!(shell_escape(Path::new("a/b/c/Bar.java")), "a/b/c/Bar.java");
    }

    #[test]
    fn shell_escape_quotes_paths_with_spaces() {
        assert_eq!(shell_escape(Path::new("with space.kt")), "'with space.kt'");
    }

    #[test]
    fn shell_escape_escapes_embedded_single_quotes() {
        // POSIX-safe: end the quote, escape the apostrophe, restart the quote.
        assert_eq!(shell_escape(Path::new("ain't.kt")), r#"'ain'\''t.kt'"#);
    }

    #[test]
    fn shell_escape_quotes_glob_metachars() {
        assert_eq!(shell_escape(Path::new("foo*.kt")), "'foo*.kt'");
        assert_eq!(shell_escape(Path::new("foo?.kt")), "'foo?.kt'");
    }
}
