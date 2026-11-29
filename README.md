# kempt

A pre-commit-friendly multi-language source formatting pipeline. It runs
language formatters, inserts license headers, and normalizes trailing
whitespace. Configured per repo via `.kempt.toml`.

Supported targets:

| Target              | Extensions               | Formatter                                                                          | Config section                 |
|---------------------|--------------------------|------------------------------------------------------------------------------------|--------------------------------|
| Kotlin              | `.kt`, `.kts`            | [ktfmt](https://github.com/kotlin/ktfmt)                                           | `[ktfmt]`                      |
| Java                | `.java`                  | [google-java-format](https://github.com/google/google-java-format)                 | `[gjf]`                        |
| Gradle dependencies | `.gradle`, `.gradle.kts` | [Gradle Dependencies Sorter](https://github.com/square/gradle-dependencies-sorter) | `[gradle-dependencies-sorter]` |
| Rust                | `.rs`                    | `rustfmt`                                                                          | `[rustfmt]`                    |

## Install

> The binary is named `kempt` everywhere. The crate is published as
> `kempt-fmt` because the shorter `kempt` name is already taken on
> crates.io by an unrelated project; that suffix shows up in the installation
> URLs and the homebrew formula filename below.

### Homebrew (macOS, Linux)

```sh
brew install ZacSweers/tap/kempt-fmt
```

### Shell installer

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/ZacSweers/kempt/releases/latest/download/kempt-fmt-installer.sh | sh
```

### Cargo

```sh
cargo install kempt-fmt
```

### Notes

A working Git 2.25 or later is required.

A working `java` (JDK 17+) on `PATH` is required to run the Gradle Dependencies
Sorter and any ktfmt or gjf configuration that does not use `native`.
A working `rustfmt` on `PATH` is required when `[rustfmt]` is enabled. kempt
formats each selected file with the edition from its `Cargo.toml` and the
nearest `rustfmt.toml`, like `cargo fmt` does.

## Quick start

In an existing repo:

```sh
kempt init             # writes .kempt.toml based on detected languages
kempt install-hook     # writes .git/hooks/pre-commit
kempt format           # format everything once
```

`kempt init` walks the repo root looking for `.kt`/`.kts`, `.java`, `.rs`,
`.gradle`, and `.gradle.kts` files, skipping generated/VCS directories like
`.git`, `build`, `target`, and `node_modules`. It tailors the starter config
based on what it finds:

- `[ktfmt]` is emitted only when Kotlin files exist
- `[gjf]` only when Java files exist
- `[gradle-dependencies-sorter]` only when Gradle scripts exist
- `[rustfmt]` only when Rust files exist.

An empty repo gets all formatter sections. The versions
written into the starter are the latest available at the time kempt was built;
an automated workflow keeps them current.

By default, `kempt init` does not configure license headers. Pass
`--license-header` to also write `config/license-header.txt` and enable
`[license-header]` in the starter config.

`kempt check` is the read-only variant. It exits non-zero if any file _would_
change. That's what you want in CI formatting checks.

## Configuration

`.kempt.toml` at the repo root. Every section is optional, missing sections
disable that step.

```toml
[ktfmt]
version = "0.65"
style = "google"           # google | kotlinlang | meta
native = "auto"            # auto | always | never
editorconfig = false        # layer supported .editorconfig properties over style

[gjf]
version = "1.35.0"
style = "google"           # google | aosp
native = "auto"            # auto | always | never

[gradle-dependencies-sorter]
version = "0.20.0"
insert-blank-lines = true

[rustfmt]

[license-header]
file = "config/license-header.txt"             # supports ${YEAR}

# Optional per-tool overrides. Either field may be omitted; the global
# [license-header].file is the fallback for `file`.
[ktfmt.license-header]
excludes = "config/license-excludes-kt.txt"

[gjf.license-header]
file = "config/license-header-java.txt"        # overrides global for .java
excludes = "config/license-excludes-java.txt"

[rustfmt.license-header]
file = "config/license-header-rust.txt"        # overrides global for .rs
excludes = "config/license-excludes-rs.txt"

[paths]
# Global excludes applied before any tool's own filter. The built-in defaults
# are ["**/build/**", "**/target/**"]; extend them without repeating them.
exclude = { extend = ["**/generated/**"] }

# Per-tool path scope. A plain array or file path replaces the default, while
# the nested extend form appends to it.
[ktfmt.paths]
# defaults: include = ["**/*.kt", "**/*.kts"], exclude = []
include = ["**/src/**/*.kt", "**/src/**/*.kts"]
exclude = "config/ktfmt-skip.txt"   # polymorphic: array or file path

[gjf.paths]
# defaults: include = ["**/*.java"], exclude = []
exclude = ["**/*Generated.java"]

[gradle-dependencies-sorter.paths]
# defaults: include = ["**/*.gradle", "**/*.gradle.kts"], exclude = []

[rustfmt.paths]
# defaults: include = ["**/*.rs"], exclude = []

[whitespace.paths]
# defaults: include = ["**/*.kt", "**/*.kts", "**/*.java", "**/*.rs"], exclude = []
include = { extend = ["**/*.md", "**/.gitignore"] }

[whitespace]
strip-trailing = true   # strip trailing space/tab/CR from every line
final-newline = true    # ensure files end with one trailing newline

[hook]
mode = "format"            # format | check
```

When configured, the license header file is a literal template. `${YEAR}` is
expanded at write-time.

`[license-header]` sets the default template used by every language.
`[ktfmt.license-header]`, `[gjf.license-header]`, and
`[rustfmt.license-header]` override per tool: `file` swaps in a different
template for that tool's languages, and `excludes` points at an exclude-list
specific to that tool. Either field is optional.
If neither the global section nor the tool override supplies a `file`, no
header is inserted for that language.

The exclude files are plain text, one glob per line, `#` comments allowed.

### ktfmt and EditorConfig

Set `[ktfmt].editorconfig = true` to let ktfmt 0.62 or later read supported EditorConfig properties. Kempt gives ktfmt each source file's absolute path, so lookup begins in that file's directory. A nested `.editorconfig` overrides matching properties from parent directories, and `root = true` stops lookup above that file. The configured ktfmt `style` remains the base, with supported EditorConfig properties layered over it.

Experimental partial formatting also preserves this lookup context with ktfmt 0.65 or later. Kempt sends the staged source through stdin and supplies the original absolute path for EditorConfig lookup, without reading or modifying the worktree source.

For IntelliJ IDEA and Android Studio, install the [ktfmt plugin](https://github.com/Kotlin/ktfmt#intellij-android-studio-and-other-jetbrains-ides), choose the same base style, and commit `.idea/ktfmt.xml`. The IDE plugin does not apply ktfmt's CLI EditorConfig layering, so mirror supported overrides in its custom style where practical and treat Kempt's hook and CI checks as authoritative.

### Gradle dependency sorting

`[gradle-dependencies-sorter]` runs Square's standalone CLI fat JAR directly.
Kempt does not apply the companion Gradle plugin or invoke Gradle tasks. It
passes only the build scripts selected by the normal Kempt scope and path
filters. `insert-blank-lines = true` matches the upstream default; set it to
`false` to keep dependency configurations adjacent.

`kempt check` sorts temporary copies and compares them with the originals, so
the check remains read-only while reporting the exact scripts that need work.

### Two kinds of excludes

kempt has two exclude mechanisms because they answer different questions:

| Where                                             | Question it answers                          | Example use                                                          |
|---------------------------------------------------|----------------------------------------------|----------------------------------------------------------------------|
| `[paths].exclude`                                 | "Should kempt touch this file at all?"       | Build output, test fixtures, generated code, vendored upstream files |
| `[<tool>.license-header].excludes` (file pointer) | "Should kempt insert a header in this file?" | Files with their own license header that should still be formatted   |

If a file matches the resolved global exclusions, kempt skips it completely, with no formatter and no header. If a file is in a license-header _excludes file_ but not in the global exclusions, kempt still formats it with its configured tool; it just will not prepend a header.

When in doubt, prefer `[paths].exclude`. Use license-header excludes only when the formatter should still run on a file that should not receive a header.

### Per-tool path scope

Each tool has its own path lists with language defaults. A plain array or file path assigned to `include` or `exclude` replaces its default. The nested `{ extend = ... }` form appends entries to the built-in default instead:

| Tool                                 | Default include                                   | Default exclude |
|--------------------------------------|---------------------------------------------------|-----------------|
| `[ktfmt.paths]`                      | `["**/*.kt", "**/*.kts"]`                         | `[]`            |
| `[gjf.paths]`                        | `["**/*.java"]`                                   | `[]`            |
| `[gradle-dependencies-sorter.paths]` | `["**/*.gradle", "**/*.gradle.kts"]`              | `[]`            |
| `[rustfmt.paths]`                    | `["**/*.rs"]`                                     | `[]`            |
| `[whitespace.paths]`                 | `["**/*.kt", "**/*.kts", "**/*.java", "**/*.rs"]` | `[]`            |

The resolved global exclusion list is applied first as a universal filter; each tool's resolved include and exclude lists then narrow further. A file is processed by a given tool iff:

- It is not matched by the resolved `[paths]` exclusions, AND
- It is matched by that tool's resolved include list, AND
- It is not matched by that tool's resolved exclude list.

License-header insertion is determined by file extension (`.kt`/`.kts`
get the kt header, `.java` gets the java header, `.rs` gets the rust header)
plus the per-tool `license-header.excludes` list. It is intentionally NOT
gated on tool path scope so you can configure `[license-header]` without
configuring `[ktfmt]` and still get headers on kt files.

Whitespace normalization is independent of license-header language detection. Any UTF-8 text file matched by the resolved `[whitespace.paths]` lists can be normalized, including Markdown and extensionless dotfiles.

### Path list forms

Every `include` and `exclude` field accepts a plain inline array or path to a text file as a replacement. Nest either form under `extend` to append it to the built-in default:

```toml
[ktfmt.paths]
include = ["**/*.kt", "**/*.kts"]      # inline
exclude = "config/ktfmt-skip.txt"      # file path

[whitespace.paths]
include = { extend = ["**/*.md", "**/.gitignore"] }

[paths]
exclude = { extend = "config/global-excludes.txt" }

[ktfmt.license-header]
excludes = "config/license-excludes-kt.txt"  # already file-path-only
```

File paths are resolved relative to the repo root. The format is:

```
# header comment
**/Generated.kt
**/build-cache/**
# another comment
**/Skip.kt
```

### File scope

`kempt format` and `kempt check` default to every **tracked** file matching
the include globs (via `git ls-files`). Scope flags adjust the file set:

| Flag                   | Effect                                                                                                                                                                      |
|------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| (none) or `--all`      | All tracked files. The default "format everything" mode. `--all` exists as an explicit alias for symmetry with the other scope flags and so suggestions can be unambiguous. |
| `--staged`             | Files in the index only. Used by the pre-commit hook.                                                                                                                       |
| `--touched`            | Files changed on the current branch since it diverged from the default branch, including committed, staged, unstaged, and non-ignored untracked files.                      |
| `--discovery=walk`     | Filesystem walk from the repo root. Includes untracked files. Does NOT consult `.gitignore`. The resolved `[paths]` exclusions are the only filter.                         |
| `<path-or-pattern>...` | Operate on files, recursive directories, or glob patterns relative to the current directory. Respects configured path exclusions.                                           |

`--all`, `--staged`, `--touched`, `--discovery=walk`, and explicit positional
paths are all mutually exclusive.

`--touched` detects the default branch from the remote's symbolic `HEAD`, with
`main`, `master`, and `trunk` fallbacks, then compares the working tree to its
merge-base with `HEAD`. Pass `--base <ref>` to override the detected branch,
for example `kempt format --touched --base upstream/main`. Formatting changes
the working tree but does not stage or re-stage files.

When `kempt check` (or `kempt format --dry-run`) finds 30 or fewer files
needing formatting, it appends a copy-pasteable command listing those files
specifically. Useful for fixing a small subset locally after a CI failure
without touching the rest of the working tree.

`--discovery=walk` is for files outside git's index, such as newly created
files that have not been staged. It does not consult `.gitignore`. In walk
mode, the resolved `[paths]` exclusions are the only filter. Use a plain `[paths].exclude` value to replace the defaults or its nested `{ extend = ... }` form to add entries. The defaults already cover `**/build/**` and `**/target/**`. The `.git/` directory is always skipped before config filters are applied.

### Config reference

Every option, with its default. A `-` in the default column means "no built-in
default; the section that contains it is what enables the feature."

| Key                                               | Default                                           | Notes                                                                                                                    |
|---------------------------------------------------|---------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------|
| `[ktfmt].version`                                 | -                                                 | Release version. Either a literal `"0.65"` or a catalog reference `{ file, key }`. Mutually exclusive with `path`.      |
| `[ktfmt].path`                                    | -                                                 | Path to a checked-in jar or native binary. Mutually exclusive with `version`.                                            |
| `[ktfmt].style`                                   | `"google"`                                        | `google` / `kotlinlang` / `meta`                                                                                         |
| `[ktfmt].native`                                  | `"auto"`                                          | `auto` / `always` / `never`. See "Native formatter binaries".                                                            |
| `[ktfmt].editorconfig`                            | `false`                                           | Layer supported EditorConfig properties over `style` for each file. Requires ktfmt 0.62 or later.                       |
| `[ktfmt.paths].include`                           | `["**/*.kt", "**/*.kts"]`                         | Array/file replaces the default; nested `{ extend = ... }` appends to it.                                                |
| `[ktfmt.paths].exclude`                           | `[]`                                              | Array/file replaces the default; nested `{ extend = ... }` appends to it.                                                |
| `[ktfmt.license-header].file`                     | inherits `[license-header].file`                  | Per-tool template override.                                                                                              |
| `[ktfmt.license-header].excludes`                 | none                                              | Path to a glob list (one per line, `#` comments).                                                                        |
| `[gjf].version`                                   | -                                                 | GitHub release version. Either a literal or a catalog reference `{ file, key }`. Mutually exclusive with `path`.         |
| `[gjf].path`                                      | -                                                 | Path to a checked-in jar or native binary. Mutually exclusive with `version`.                                            |
| `[gjf].style`                                     | `"google"`                                        | `google` / `aosp`                                                                                                        |
| `[gjf].native`                                    | `"auto"`                                          | `auto` / `always` / `never`. See "Native gjf".                                                                           |
| `[gjf.paths].include`                             | `["**/*.java"]`                                   | Array/file replaces the default; nested `{ extend = ... }` appends to it.                                                |
| `[gjf.paths].exclude`                             | `[]`                                              | Array/file replaces the default; nested `{ extend = ... }` appends to it.                                                |
| `[gjf.license-header].file`                       | inherits `[license-header].file`                  | Per-tool template override.                                                                                              |
| `[gjf.license-header].excludes`                   | none                                              | Path to a glob list.                                                                                                     |
| `[gradle-dependencies-sorter].version`            | -                                                 | Maven Central CLI version. Either a literal or a catalog reference `{ file, key }`. Mutually exclusive with `path`.      |
| `[gradle-dependencies-sorter].path`               | -                                                 | Path to a checked-in fat JAR or executable CLI. Mutually exclusive with `version`.                                       |
| `[gradle-dependencies-sorter].insert-blank-lines` | `true`                                            | Insert blank lines between different dependency configurations.                                                          |
| `[gradle-dependencies-sorter.paths].include`      | `["**/*.gradle", "**/*.gradle.kts"]`              | Array/file replaces the default; nested `{ extend = ... }` appends to it.                                                |
| `[gradle-dependencies-sorter.paths].exclude`      | `[]`                                              | Array/file replaces the default; nested `{ extend = ... }` appends to it.                                                |
| `[rustfmt.paths].include`                         | `["**/*.rs"]`                                     | Array/file replaces the default; nested `{ extend = ... }` appends to it.                                                |
| `[rustfmt.paths].exclude`                         | `[]`                                              | Array/file replaces the default; nested `{ extend = ... }` appends to it.                                                |
| `[rustfmt.license-header].file`                   | inherits `[license-header].file`                  | Per-tool template override.                                                                                              |
| `[rustfmt.license-header].excludes`               | none                                              | Path to a glob list.                                                                                                     |
| `[license-header].file`                           | -                                                 | Default license header template, `${YEAR}` expanded at write time. Section absence = no header insertion.                |
| `[paths].exclude`                                 | `["**/build/**", "**/target/**"]`                 | Global filter. Array/file replaces the default; nested `{ extend = ... }` appends to it.                                 |
| `[whitespace].strip-trailing`                     | `true`                                            | Strip trailing space/tab/CR on every line.                                                                               |
| `[whitespace].final-newline`                      | `true`                                            | Ensure files end with exactly one `\n`.                                                                                  |
| `[whitespace.paths].include`                      | `["**/*.kt", "**/*.kts", "**/*.java", "**/*.rs"]` | Array/file replaces the default; nested `{ extend = ... }` appends to it.                                                |
| `[whitespace.paths].exclude`                      | `[]`                                              | Array/file replaces the default; nested `{ extend = ... }` appends to it.                                                |
| `[hook].mode`                                     | `"format"`                                        | `format` formats and re-stages. `check` fails the commit if changes are needed.                                          |

Sections that are entirely optional: `[ktfmt]`, `[gjf]`,
`[gradle-dependencies-sorter]`, `[rustfmt]`,
`[license-header]`, `[ktfmt.license-header]`, `[gjf.license-header]`,
`[rustfmt.license-header]`.
Omitting a section disables that step. `[paths]`, `[whitespace]`, and
`[hook]` are always present (with the defaults above).

## Subcommands

| Command              | Behavior                                                                                                                                 |
|----------------------|------------------------------------------------------------------------------------------------------------------------------------------|
| `kempt format`       | Format files in place.                                                                                                                   |
| `kempt check`        | Dry-run; exits non-zero if changes are needed. Suitable for CI.                                                                          |
| `kempt init`         | Scaffold `.kempt.toml`. Detects source files and Gradle scripts to decide which sections to write.                                       |
| `kempt install-hook` | Write a `.git/hooks/pre-commit` that calls `kempt hook`.                                                                                 |
| `kempt hook`         | Run as the pre-commit hook. Not normally invoked manually.                                                                               |
| `kempt update`       | Download formatter artifacts per config. Pre-warms the cache.                                                                            |
| `kempt upgrade`      | Bump tool versions in `.kempt.toml` to the latest upstream release. Preserves comments and formatting. `--dry-run` previews.             |
| `kempt vendor`       | Download and copy formatter binaries into the repo for check-in (default dir `config/bin/`). Prints the `path = "..."` snippet to paste. |
| `kempt cache list`   | Show cached artifacts and their sizes.                                                                                                   |
| `kempt cache prune`  | Remove cached artifacts not referenced by `.kempt.toml`.                                                                                 |

### Flags

`kempt format` and `kempt check` share the same flag set:

| Flag                        | Default                        | Effect                                                                                    |
|-----------------------------|--------------------------------|-------------------------------------------------------------------------------------------|
| `--all`                     | (the implicit default)         | All tracked files. Explicit alias of the default for unambiguous suggestions.             |
| `--staged`                  | off                            | Only files in the git index.                                                              |
| `--discovery=<vcs\|walk>`   | `vcs`                          | `walk` walks the filesystem; doesn't consult `.gitignore`.                                |
| `--dry-run` (`format` only) | off                            | Preview without writing. Equivalent to `kempt check`.                                     |
| `--force`                   | off                            | Allow positional targets to bypass resolved global and per-tool path exclusions.          |
| `<path-or-pattern>...`      | -                              | Process files, recursive directories, or glob patterns relative to the current directory. |
| `--config <PATH>`           | `.kempt.toml` in the repo root | Override the config file path.                                                            |

`--all`, `--staged`, `--discovery=walk`, and explicit positional paths are
mutually exclusive.

Positional glob patterns use the same syntax as Kempt's configured path
patterns. Quote them when the shell would otherwise expand them first, for
example `kempt format 'src/**/*.kt'`. Positional targets respect global and
per-tool path exclusions by default; pass `--force` to override them. Resolved tool include filters and `license-header.excludes` still apply.

`kempt init` takes `--license-header` to add `[license-header]` and write a
starter `config/license-header.txt`.

`kempt install-hook` takes `--force` to overwrite an existing pre-commit
hook (default refuses).

`kempt vendor` takes `--dir <PATH>` (default `config/bin`) for the target
directory.

`kempt cache prune` takes `--all` to wipe every cached artifact regardless
of config.

### Failure messages

When `kempt check` finds something wrong it prints the offending file paths
followed by an actionable trailer that's tailored to scope and content:

- Default scope, files need formatting:
  `kempt: 3 files need formatting. Run `kempt format --all` to apply.`
  When the count is `<= 30`, a copy-pasteable per-file command is appended.
- `--staged`: trailer suggests `kempt format --staged`.
- `--discovery=walk`: trailer suggests `kempt format --discovery=walk`.
- Hook in `[hook] mode = "check"`: trailer reminds about
  `git commit --no-verify` as the bypass.
- Mixed format diffs plus parse errors: trailer says "fix the syntax errors
  above, then run `kempt format` for the rest."
- Pure parse errors: trailer says formatting can't proceed until they're
  fixed.

ktfmt, gjf, and Gradle Dependencies Sorter parse errors are surfaced while JVM
warning noise is filtered out, so the actual error is what you read.

## Pre-commit hook

`kempt install-hook` writes a one-line `.git/hooks/pre-commit` that calls
`kempt hook`.

`.git/hooks/pre-commit` is local Git metadata though. If you want the hook script to
be shared, commit it in a tracked path (such as `.githooks/pre-commit`), make
that script call `kempt hook`, and ask developers to run a one-time setup:

```sh
git config core.hooksPath .githooks
```

If you do not want a tracked hook script, each developer who wants the default
local Git hook must run `kempt install-hook` after cloning instead.

After installing the hook, keep using the normal Git flow: stage the files you
want to commit and run `git commit`. In the default `format` mode, the hook
formats matching staged files and re-stages only the files it changed before the
commit continues. Running `kempt format --all` once after setup is a good way to
baseline an existing repo before relying on the hook for incremental changes.

The hook does, in order:

1. Collect staged files matching the config's path globs.
2. Refuse to run if any of those files have unstaged modifications. This is
   the "partial staging" case where formatting and re-staging would silently pull
   unstaged hunks into the commit. kempt doesn't pretend that this is a
   desirable situation, instead refusing to proceed and asking you to pick one
   of three escape hatches:
   1. Stage the rest
   2. `git stash --keep-index`
   3. Commit with `--no-verify`.
3. Run the full pipeline (license headers, whitespace, Gradle dependency
   sorting, ktfmt, gjf, rustfmt).
4. `git add --force` the formatted files back to the index (--force so tracked files
   inside ignored directories can still be re-staged).

Set `[hook] mode = "check"` to make the hook fail on any required change
instead of formatting in place.

### Partial file formatting

kempt's in-process formatting steps, including whitespace normalization and
license-header insertion, support partially staged files by updating the Git
index directly.

GJF and ktfmt (`0.65` or later) also support partial formatting of files, but must
be enabled explicitly:

- set the `KEMPT_EXPERIMENTAL_PARTIAL_KTFMT` env flag to allow partially staged ktfmt-managed Kotlin files
- set the `KEMPT_EXPERIMENTAL_PARTIAL_GJF` env flag to allow partially staged GJF-managed Java files

kempt formats the staged content and updates the index directly, without
staging unrelated worktree hunks. Gradle Dependencies Sorter does not support
partial-file formatting, so partially staged Gradle scripts still use the
refusal path above.

## CI

The cache lives at `~/.kempt/cache/` by default. Point it elsewhere with
`KEMPT_CACHE_DIR`. Cached artifacts are versioned, so the cache key is just
the contents of `.kempt.toml`.

### GitHub Actions

```yaml
name: format-check
on: [push, pull_request]

jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v6
      - uses: actions/setup-java@v5
        with:
          distribution: zulu
          java-version: '21'
      - uses: ZacSweers/kempt@main
        with:
          cache: true
```

What to cache:

- `~/.kempt/cache/` (or wherever `KEMPT_CACHE_DIR` points). Formatter
  artifacts are usually 5 to 30 MiB each.

What not to cache:

- The Rust toolchain. kempt is shipped as a static binary; no `cargo`
  required at run time.

The reusable action installs kempt, runs `kempt update`, then runs
`kempt check`. Its cache step is optional, so you can also keep caching
separate when your workflow supports parallel setup:

```yaml
      - parallel:
          - uses: actions/setup-java@v5
            with:
              distribution: zulu
              java-version: '21'
          - uses: actions/cache@v6
            with:
              path: ~/.kempt/cache
              # If referencing a Gradle version catalog, add that here too
              # e.g., hashFiles('.kempt.toml', 'gradle/libs.versions.toml')
              key: kempt-${{ hashFiles('.kempt.toml') }}

      - uses: ZacSweers/kempt@main
```

#### Manual CI setup

For reference, the reusable action is equivalent to these steps:

```yaml
      - uses: actions/cache@v6
        with:
          path: ~/.kempt/cache
          # If referencing a Gradle version catalog, add that here too
          # e.g., hashFiles('.kempt.toml', 'gradle/libs.versions.toml')
          key: kempt-${{ hashFiles('.kempt.toml') }}
      - name: Install kempt
        run: |
          curl --proto '=https' --tlsv1.2 -LsSf \
            https://github.com/ZacSweers/kempt/releases/latest/download/kempt-fmt-installer.sh | sh
      - name: Pre-warm cache
        run: kempt update
      - name: Check formatting
        run: kempt check
```

`kempt update` is optional; the formatter will download on demand. Splitting
it out makes the failure mode (network down vs. real format error) easier to
read in CI logs. Set `update: false` to skip that pre-warm step.

## Versioning the formatter binaries

Pin `version = "..."` in each tool's section. The cache is version-suffixed,
so multiple repos with different pins coexist without re-downloading. To
update, change the version in `.kempt.toml`, run `kempt update`, then
`kempt cache prune` to drop the old artifact.

### `kempt upgrade`

Bump the literal `version = "..."` entries in `.kempt.toml` to the latest
upstream release in one shot:

```sh
kempt upgrade            # apply
kempt upgrade --dry-run  # preview
```

Comments and formatting in `.kempt.toml` are preserved (the rewrite goes
through `toml_edit`). Sections that use `path = "..."` (vendored binaries)
or a catalog reference are skipped with a note explaining where to make
the change. After a successful upgrade, run `kempt update` to download the
new artifacts into the cache.

This is the offline-style equivalent of running Renovate locally.

### Catalog references (Gradle `libs.versions.toml`)

If you already track formatter versions in a Gradle version catalog,
`version` accepts a reference table instead of a literal:

```toml
[ktfmt]
version = { file = "gradle/libs.versions.toml", key = "ktfmt" }

[gjf]
version = { file = "gradle/libs.versions.toml" }   # key defaults to "gjf"

[gradle-dependencies-sorter]
version = { file = "gradle/libs.versions.toml" }
# key defaults to "gradle-dependencies-sorter"
```

kempt resolves the reference by reading the catalog's `[versions]` table
at startup. The `key` field defaults to the tool's config-section name
so the common case is even shorter:

```toml
[ktfmt]
version = { file = "gradle/libs.versions.toml" }
```

Resolution rules:
- Path is relative to the repo root (or absolute).
- Only literal version strings are accepted; structured "rich" Gradle
  versions (`{ strictly = "1.0", require = "..." }`) error with a clear
  message.
- The catalog file is parsed at most once per kempt invocation, even if
  multiple tools reference the same file.

This works well with **Dependabot**, which doesn't natively understand
`.kempt.toml`: keep a dummy `[libraries]` entry in `libs.versions.toml`
that Dependabot can spot, and Renovate-style customization isn't needed.

### Auto-updating with Renovate

Renovate has no built-in knowledge of `.kempt.toml`, but its custom regex
manager covers it cleanly. Add this to your `renovate.json`:

```json
{
  "customManagers": [
    {
      "customType": "regex",
      "fileMatch": ["(^|/)\\.kempt\\.toml$"],
      "matchStrings": [
        "\\[ktfmt\\][^\\[]*?version\\s*=\\s*\"(?<currentValue>[^\"]+)\""
      ],
      "datasourceTemplate": "github-releases",
      "depNameTemplate": "Kotlin/ktfmt"
    },
    {
      "customType": "regex",
      "fileMatch": ["(^|/)\\.kempt\\.toml$"],
      "matchStrings": [
        "\\[gjf\\][^\\[]*?version\\s*=\\s*\"(?<currentValue>[^\"]+)\""
      ],
      "datasourceTemplate": "maven",
      "registryUrlTemplate": "https://repo1.maven.org/maven2",
      "depNameTemplate": "com.google.googlejavaformat:google-java-format"
    },
    {
      "customType": "regex",
      "fileMatch": ["(^|/)\\.kempt\\.toml$"],
      "matchStrings": [
        "\\[gradle-dependencies-sorter\\][^\\[]*?version\\s*=\\s*\"(?<currentValue>[^\"]+)\""
      ],
      "datasourceTemplate": "maven",
      "registryUrlTemplate": "https://repo1.maven.org/maven2",
      "depNameTemplate": "com.squareup:sort-gradle-dependencies-app"
    }
  ]
}
```

Each manager scans `.kempt.toml`, finds the first `version = "..."` after a
matching tool section header, and tracks the
corresponding upstream release. Renovate opens a PR per release.

`[^\[]*?` in the match string keeps the lookahead within the current
section, so a later section's `version` value isn't matched by the wrong
manager. Tool sections that use `path = "..."` instead of `version` are
skipped automatically (no `version` line to match).

### Dependabot

Dependabot does not support arbitrary regex-based managers, so there is no
direct equivalent for `.kempt.toml`. If Dependabot is a hard requirement,
the workaround is to keep the version pin in a file Dependabot already
understands (e.g., a Gradle `libs.versions.toml`) and copy it into
`.kempt.toml` manually or via a small CI step.

### Native formatter binaries

ktfmt 0.65+ and gjf 1.20.0+ publish GraalVM-native binaries alongside their JVM
jars. They start without JVM warmup, don't need a JDK, and avoid the JVM
`--add-opens` flags. ktfmt 0.65 publishes compressed archives for macOS ARM64,
Linux x86-64, and Windows x86-64. gjf publishes raw `darwin-arm64`,
`linux-x86-64`, `linux-arm64` (1.26.0+), and `windows-x86-64` executables.
Neither formatter publishes an Intel macOS binary, and ktfmt 0.65 does not
publish a Linux ARM64 binary.

`[ktfmt].native` and `[gjf].native` control which artifact kempt downloads:

- `auto` (default): native when published for this platform + version, jar
  otherwise.
- `always`: native always; errors if not published for the host.
- `never`: jar always.

Version-managed Gradle Dependencies Sorter installations always use the JVM.

### Checking in the binaries (hermetic / offline builds)

If you want full reproducibility or your CI can't reach Maven Central and
GitHub releases, commit the formatter binaries and point at them with
`path` instead of `version`:

```sh
kempt vendor                    # downloads (if needed) and copies into config/bin/
kempt vendor --dir tools/bin    # custom directory
```

`vendor` skips any tool already using `path = ...` and prints the snippet
to paste into `.kempt.toml`:

```toml
[ktfmt]
path = "config/bin/ktfmt-0.62.jar"

[gjf]
path = "config/bin/gjf-1.35.0.jar"

[gradle-dependencies-sorter]
path = "config/bin/gradle-dependencies-sorter-0.20.0.jar"
```

`path` and `version` are mutually exclusive; exactly one must be set per
tool. Relative paths resolve against the repo root, absolute paths are used
as-is. When `path` is set, kempt never touches the cache for that tool:

- `kempt update` skips it.
- `kempt cache prune` ignores it.
- `kempt format` and the hook run the in-repo binary directly.

If the file is missing at the resolved path, kempt errors out with the full
path so you can spot the typo quickly.

## Reusing kempt from Rust

Depend on [`kempt-core`](crates/kempt-core/README.md) for formatter caching and in-process command APIs. The CLI uses the same library and cache. Default library features include the cache API without HTTP/TLS dependencies.

```toml
[dependencies]
kempt-core = { path = "../kempt/crates/kempt-core" }
```

See the [embedding guide](crates/kempt-core/README.md#embedding-ktfmt) for reviewed checksums, custom downloaders, and optional command APIs.

## License

Apache 2.0. See [LICENSE](LICENSE.txt).
