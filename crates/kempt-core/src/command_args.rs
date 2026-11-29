// Copyright (C) 2026 Zac Sweers
// SPDX-License-Identifier: Apache-2.0
//! Platform-aware command-line argument batching.

use std::ffi::OsString;
use std::path::PathBuf;

/// Conservative command-line budget in encoded bytes.
///
/// Windows limits the complete command line to 32,767 UTF-16 code units. Kempt
/// uses half that limit so executable paths, quoting, and other fixed
/// invocation details have ample headroom. Unix uses 100 KiB, well below the
/// usual `ARG_MAX` values.
const ARGUMENT_BUDGET: usize = if cfg!(windows) { 16 * 1024 } else { 100 * 1024 };

/// Split `paths` into contiguous chunks that fit within [`ARGUMENT_BUDGET`]
/// after accounting for `fixed_args`.
pub(crate) fn path_chunks<'a>(fixed_args: &[OsString], paths: &'a [PathBuf]) -> Vec<&'a [PathBuf]> {
    path_chunks_with_budget(fixed_args, paths, ARGUMENT_BUDGET)
}

fn path_chunks_with_budget<'a>(
    fixed_args: &[OsString],
    paths: &'a [PathBuf],
    total_budget: usize,
) -> Vec<&'a [PathBuf]> {
    let fixed_size = fixed_args
        .iter()
        .map(|arg| arg.as_os_str().len() + 1)
        .sum::<usize>();
    let path_budget = total_budget.saturating_sub(fixed_size).max(1);
    let mut chunks = Vec::new();
    let mut start = 0;
    let mut size = 0usize;

    for (index, path) in paths.iter().enumerate() {
        let path_size = path.as_os_str().len() + 1;
        if size.saturating_add(path_size) > path_budget && index > start {
            chunks.push(&paths[start..index]);
            start = index;
            size = 0;
        }
        size = size.saturating_add(path_size);
    }

    if start < paths.len() {
        chunks.push(&paths[start..]);
    }
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(items: &[&str]) -> Vec<PathBuf> {
        items.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn empty_paths_produce_no_chunks() {
        assert!(path_chunks_with_budget(&[], &[], 100).is_empty());
    }

    #[test]
    fn paths_fit_in_one_chunk_under_budget() {
        let paths = paths(&["a.kt", "b.kt", "c.kt"]);
        let chunks = path_chunks_with_budget(&[], &paths, 100);
        assert_eq!(chunks, vec![paths.as_slice()]);
    }

    #[test]
    fn fixed_arguments_reduce_the_path_budget() {
        let paths = paths(&["aaaaaaaaaa", "bbbbbbbbbb", "cccccccccc"]);
        let fixed = vec![OsString::from("123456789")];

        let chunks = path_chunks_with_budget(&fixed, &paths, 32);

        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0], &paths[0..2]);
        assert_eq!(chunks[1], &paths[2..3]);
    }

    #[test]
    fn single_path_larger_than_budget_gets_its_own_chunk() {
        let paths = paths(&["this/is/a/very/long/path/that/exceeds/budget.kt"]);
        let chunks = path_chunks_with_budget(&[], &paths, 5);
        assert_eq!(chunks, vec![paths.as_slice()]);
    }

    #[test]
    fn path_chunks_preserve_order() {
        let paths = paths(&["a", "b", "c", "d", "e"]);
        let chunks = path_chunks_with_budget(&[], &paths, 4);
        let flattened = chunks
            .iter()
            .flat_map(|chunk| chunk.iter())
            .collect::<Vec<_>>();
        assert_eq!(flattened, paths.iter().collect::<Vec<_>>());
    }
}
