# Changelog

## [Unreleased]

## [0.7.0]

_2026-12-01_

## [0.6.0]

_2026-12-01_

## [0.5.0]

_2026-12-01_

- Split the reusable APIs into `kempt-core`. Keep `kempt-fmt` as the CLI package that installs `kempt`.

- Expose ktfmt release metadata and checksum-verified installs with shared download coordination, cache repair, and an optional HTTP client for Rust embedding.

- Add a feature-gated Rust library for caching arbitrary tools, executing typed kempt commands, and parsing CLI arguments without spawning kempt.
- Publish cached artifacts atomically using unique staging directories so concurrent downloads and interrupted downloads cannot leave partial cache entries.
- Fix Rust formatting so it changes and reports only the selected files. kempt used `cargo fmt`, which also formats the rest of the package, so it could rewrite unselected files, such as unstaged files in the pre-commit hook. One unformatted file also made every checked Rust file fail. kempt now runs `rustfmt` on each selected file.

## [0.4.0]

_2026-10-07_

- Support ktfmt 0.65 native release archives on macOS ARM64, Linux x86-64, and Windows x86-64, with automatic JVM jar fallback on other platforms.
- Format and re-stage large file sets without hitting operating-system command-line limits, including on Windows.
- Add opt-in ktfmt EditorConfig support, including for partially staged files, and explain how to use the same settings in IntelliJ IDEA and Android Studio.

## [0.3.1]

_2026-07-28_

- Support nested `{ extend = ... }` path includes and excludes, allowing whitespace normalization to add other paths without repeating Kempt's defaults.
- Add Gradle dependency sorting for `.gradle` and `.gradle.kts` files through
  Square's standalone Gradle Dependencies Sorter CLI.

## [0.3.0]

_2026-07-14_

- Keep hook subprocess parsing stable when Git diff customization or JVM
  environment-option announcements would otherwise alter captured output.
- Add `--touched` to format or check files changed on the current branch,
  including committed, staged, unstaged, and non-ignored untracked files.
- Support files, recursive directories, and glob patterns as explicit
  `format` and `check` targets. These respect global and per-tool path
  exclusions unless `--force` is passed.

## [0.2.1]

_2026-07-07_

- Support partially staged files for in-process formatting steps such as
  whitespace normalization by updating the Git index directly.

## [0.2.0]

_2026-06-30_

- Add a reusable GitHub Action for installing Kempt and checking formatting.
- Preserve Kotlin script shebangs when inserting license headers.
- Add experimental partial-staging support for ktfmt-managed Kotlin files behind
  `KEMPT_EXPERIMENTAL_PARTIAL_KTFMT`. Note this requires ktfmt `0.65`+.

## [0.1.2]

_2026-06-22_

- Make `kempt init` license-header scaffolding opt-in with `--license-header`.

## [0.1.1]

_2026-06-21_

- Re-stage hook-formatted files with `git add --force` so tracked files inside
  ignored directories do not fail the commit hook.

## [0.1.0]

_2026-06-12_

- Fix "Nothing to do" always being printed.
- Add experimental partial-staging support for GJF-managed Java files behind `KEMPT_EXPERIMENTAL_PARTIAL_GJF`.
- Add Rust formatting and license-header support through `cargo fmt`.

## [0.0.4]

_2026-05-04_

- Always run `git add` on previously staged files after running formatting.

## [0.0.3]

_2026-05-03_

## [0.0.2]

_2026-05-03_

## [0.0.1]

_2026-05-03_

Initial release
