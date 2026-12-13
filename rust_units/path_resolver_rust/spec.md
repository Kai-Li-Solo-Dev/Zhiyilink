# spec.md — path_resolver_rust

## Goal
Pre-indexed O(1) path resolver and closed 5-bucket reference classifier for `zhiyilink` v0.2.
Translates raw path references extracted from spec sections into a deterministic, sorted, deduplicated `RefBuckets` seam for `linker_rust`, without leaking internal classification steps or guessing ambiguous references into `resolved`.

## Scope
- Pure Rust (`std` only; zero filesystem I/O).
- Consumes `ScopeLedger` / `FileEntry` (from `scope_rust`) and `sorted_unique` (from `core_verdict`). NEVER redeclare `ScopeLedger` or `FileEntry` in `型別.rs` (Zhiyi inlines upstream `型別.rs` automatically).
- `型別.rs` MUST ONLY declare `PathIndex` (with `std::collections::{HashMap, HashSet}`, `#[derive(Debug, Clone, Default, PartialEq, Eq)]`), `PathClass`, and `RefBuckets`.
- In `cases_*.json`, construct `&PathIndex { ... }` literals directly (never call `build_path_index(...)` inside case expressions), and include `reason: String::new()` on `FileEntry` and `..Default::default()` on `ScopeLedger`.
- Owns path normalization, relative-to-spec-dir resolution, excluded-path detection, placeholder filtering, and fail-closed `CaseMismatch` / `Ambiguous` / `Shorthand` / `Missing` classification.
- Out of scope: symbol matching, 5-tier linking, `LinkRecord` construction, verdict decisions, and filesystem walking.

## Requirements
1. **Path Normalization & Relative Join** (`normalize_rel_path`, `join_spec_relative`):
   - `normalize_rel_path(raw: &str) -> String`: converts `\` to `/`, collapses `.` and empty segments, resolves `..` via a stack; returns `""` if `..` escapes above repo root or input is empty.
   - `join_spec_relative(spec_uri: &str, raw_ref: &str) -> String`: joins `raw_ref` against `spec_uri`'s parent directory (if any) and normalizes via `normalize_rel_path`.
2. **Placeholder Detection** (`is_placeholder_ref`):
   - `is_placeholder_ref(raw: &str, custom_prefixes: &[String]) -> bool`: returns `true` ONLY for universal syntax shapes (`<...>/`, `{...}/`, leading `path/to/`, or containing `...`) OR any non-empty prefix in `custom_prefixes` matching the normalized path.
3. **Pre-Indexed Lookup Table** (`build_path_index`, `is_excluded_path`):
   - `build_path_index(ledger: &ScopeLedger) -> PathIndex`: builds O(1) lookup structures once per scan (`scanned_set`, `excluded_files_set`, normalized `excluded_dirs`, lowercase `lower_map`, `basename_map`, and sorted `scanned_sorted`). `excluded_files_set` MUST include: (a) every normalized non-empty `.uri` from `ledger.excluded_files`, (b) every normalized non-empty path from `ledger.ignored_other_files` (existing non-target repo files such as `core_conformance.json` or `zhiyilink.toml`), and (c) every ancestor directory prefix of every normalized path in `ledger.scanned_files`, `ledger.ignored_other_files`, and `ledger.excluded_files` (stored in `excluded_files_set` for exact-match directory recognition — NEVER added to `excluded_dirs`, so nonexistent files under existing directories still classify as `Missing`). `PathIndex` MUST derive `Debug, Clone, Default, PartialEq, Eq`, and all lookup helpers MUST borrow `index: &PathIndex` (never take `PathIndex` by value).
   - `is_excluded_path(norm: &str, index: &PathIndex) -> bool`: returns `true` if `norm` is in `excluded_files_set` or equals / sits under any directory in `excluded_dirs`.
4. **Fail-Closed 5-Stage Single-Ref Resolution** (`match_case_mismatch`, `match_basename`, `match_suffix_shorthand`, `resolve_one_ref`):
   - `resolve_one_ref(spec_uri: &str, raw_ref: &str, index: &PathIndex, placeholder_prefixes: &[String]) -> PathClass` resolves in strict priority order:
     - (a) Placeholder → `PathClass::Placeholder`
     - (b) Relative to `spec_uri` dir (`rel`): exact in `scanned_set` → `Resolved(rel)`; in excluded → `Excluded`
     - (c) Repo-root exact (`root`): exact in `scanned_set` → `Resolved(root)`; in excluded → `Excluded`
     - (d) Case-insensitive hit on `rel` or `root` (`match_case_mismatch`) → `PathClass::CaseMismatch`
     - (e) Single-segment basename (`!root.contains('/')`, `match_basename`): 1 hit → `Resolved(hit)`, >1 hits → `PathClass::Ambiguous`
     - (f) Multi-segment suffix (`root.contains('/')`, `match_suffix_shorthand`): ends with `"/{root}"` and `f != root` → `PathClass::Shorthand`
     - (g) Otherwise → `PathClass::Missing`
5. **Closed 5-Bucket Seam Output** (`classify_refs`):
   - `classify_refs(spec_uri: &str, raw_refs: &[String], index: &PathIndex, placeholder_prefixes: &[String]) -> RefBuckets`:
   - Every input ref lands in exactly one bucket: `Resolved(p)` → `resolved` (stores resolved `p`); `Excluded` → `excluded`; `Placeholder` → `placeholder`; `CaseMismatch`/`Ambiguous`/`Shorthand` → `unresolved`; `Missing` → `missing`.
   - All 5 buckets are sorted and deduplicated via `sorted_unique`.
   - Never emits trivial 1-line enum constructor wrappers; every function obeys Rust simplicity bounds (`paths <= 10`, `nesting <= 3`, `lines <= 40`).

## Required Entrypoints
- `build_path_index`
- `classify_refs`
