# spec.md — linker_rust

## Goal
Deterministic L0 Linker for `zhiyilink` v0.2 consuming `path_resolver_rust`'s `PathIndex` and `RefBuckets` seam.
Performs 5-tier spec-to-code matching (`explicit`, `qualified`, `colocated`, `unique`, `file_ref`) and bidirectional coverage accounting (`present_targets` and `uncovered_targets`) in ~11–13 cohesive Rust functions.

## Scope
- Pure Rust (`std` only; zero filesystem I/O).
- Upstream types and functions ALREADY inlined by Zhiyi (NEVER redeclare ANY of these in `型別.rs` and NEVER write `use crate::...` for them):
  - From `core_verdict`: `TargetRecord { target_id: String, uri: String, kind: String, fingerprint: Option<String> }`, `LinkRecord { spec_id: String, spec_uri: String, status: String, rule_id: Option<String>, spec_hash: Option<String>, targets: Vec<TargetRecord>, missing_refs: Vec<String>, unresolved_refs: Vec<String> }`, `sorted_unique(&[String]) -> Vec<String>`.
  - From `scope_rust`: `ScopeLedger { scanned_files: Vec<String>, excluded_files: Vec<FileEntry>, excluded_dirs: Vec<String>, .. }`, `FileEntry { uri: String, reason: String }`.
  - From `readers_rust`: `PartSide { Spec, Code }`, `SectionRole { Active, Reference, Snapshot, Ignored }`, `Part { id, uri, side, start_line, end_line, norm_hash, section_role, symbols, literals, paths, explicit_links }`.
  - From `path_resolver_rust`: `PathIndex`, `PathClass`, `RefBuckets { resolved, excluded, placeholder, unresolved, missing }`, `build_path_index(&ScopeLedger) -> PathIndex`, `classify_refs(&str, &[String], &PathIndex, &[String]) -> RefBuckets`.
- `型別.rs` MUST ONLY declare `LinkDiagnostics` and `LinkerOutput` (both `#[derive(Debug, Clone, Default, PartialEq, Eq)]` with `use std::collections::{HashMap, HashSet};`). Note: `LinkRecord` does NOT derive `Default`, so `LinkDiagnostics` should NOT derive `Default` (only `#[derive(Debug, Clone, PartialEq, Eq)]`).
- In `cases_*.json`, construct literal structs directly (`&PathIndex::default()`, `Part { ..Default::default() }`, `ScopeLedger { ..Default::default() }`, `TargetRecord { ... }`, `LinkRecord { ... }`); NEVER call helper functions inside `cases_*.json` expressions.
- Out of scope: path normalization, `../` resolution, excluded-dir/placeholder detection (all owned by `path_resolver_rust`), verdict decisions (owned by `core_verdict`), and filesystem I/O.

## Requirements
1. **Target Construction & Deduplication** (`make_symbol_target`, `make_file_target`, `dedup_targets`):
   - `make_symbol_target(part: &Part) -> TargetRecord`: sets `target_id = part.id`, `uri = part.uri`, `kind = "symbol"`, `fingerprint = Some(part.norm_hash)` (if `part.norm_hash` is empty, `None`).
   - `make_file_target(uri: &str, file_hashes: &HashMap<String, String>) -> TargetRecord`: sets `target_id = uri`, `uri = uri`, `kind = "file"`, `fingerprint = file_hashes.get(uri).cloned()`.
   - `dedup_targets(targets: Vec<TargetRecord>) -> Vec<TargetRecord>`: deduplicates by `target_id` (first seen kept) and sorts ascending by `target_id`.
2. **5-Tier Deterministic Matching** (`tier_explicit`, `tier_qualified`, `tier_colocated`, `tier_unique`, `tier_file_ref`):
   - `tier_explicit(spec: &Part, code_parts: &[Part], file_hashes: &HashMap<String, String>, index: &PathIndex, placeholder_prefixes: &[String]) -> (Vec<TargetRecord>, RefBuckets)`:
     - Partition `spec.explicit_links` into exact `code_parts` ID matches (emitted as `make_symbol_target`) and remaining file refs (classified via `classify_refs(&spec.uri, &remaining, index, placeholder_prefixes)`, with `resolved` emitted as `make_file_target`). Returns `(dedup_targets(targets), buckets)`.
   - `tier_qualified(spec: &Part, code_parts: &[Part]) -> Vec<TargetRecord>`:
     - Matches any `sym` in `spec.symbols` containing `.` or `::` against `code_parts` whose `symbols` contain `sym` or whose `id` ends with `format!("::{sym}")`. Returns `dedup_targets(...)`.
   - `tier_colocated(spec: &Part, resolved_uris: &[String], code_parts: &[Part]) -> Vec<TargetRecord>`:
     - Matches any `sym` in `spec.symbols` against `code_parts` whose `uri` is in `resolved_uris` and whose `symbols` contain `sym`. Returns `dedup_targets(...)`.
   - `tier_unique(spec: &Part, code_parts: &[Part]) -> Vec<TargetRecord>`:
     - For each `sym` in `spec.symbols` with `sym.len() >= 4`, if **exactly 1** `Part` in `code_parts` has `symbols` containing `sym`, emit `make_symbol_target(part)`. Returns `dedup_targets(...)`.
   - `tier_file_ref(resolved_uris: &[String], file_hashes: &HashMap<String, String>) -> Vec<TargetRecord>`:
     - Emits `make_file_target(uri, file_hashes)` for each `uri` in `resolved_uris`. Returns `dedup_targets(...)`.
3. **Single-Spec Linking & Multi-Way Diagnostics** (`link_one_spec`):
   - `link_one_spec(spec: &Part, code_parts: &[Part], file_hashes: &HashMap<String, String>, index: &PathIndex, placeholder_prefixes: &[String]) -> LinkDiagnostics`:
   - If `spec.section_role != SectionRole::Active`: emits `LinkRecord` with `status = "non_binding"`, `rule_id = Some("linker.v2.non_binding")`, `spec_hash = Some(spec.norm_hash)` (or `None` if empty), empty targets/missing/unresolved, and empty `excluded_refs`/`placeholder_refs`.
   - Otherwise classifies `spec.paths` via `classify_refs(&spec.uri, &spec.paths, index, placeholder_prefixes)`, evaluates tiers in strict priority (`explicit` → `qualified` → `colocated` → `unique` → `file_ref`) selecting the first non-empty tier with `status = "linked"` and `rule_id = Some("linker.v2.<tier>")` (or `status = "unlinked"`, `rule_id = None` if all empty), and merges `missing_refs`, `unresolved_refs`, `excluded_refs`, `placeholder_refs` from both `spec.paths` and `spec.explicit_links` via `sorted_unique`.
4. **Bidirectional Accounting** (`compute_present_targets`, `compute_uncovered_targets`):
   - `compute_present_targets(code_parts: &[Part], file_hashes: &HashMap<String, String>) -> Vec<String>`: sorted unique union of all `code_part.id` and all keys in `file_hashes`.
   - `compute_uncovered_targets(links: &[LinkRecord], present_targets: &[String]) -> Vec<String>`: using two `HashSet<&str>`s (`covered_ids` and `covered_uris` from all `links` where `status == "linked"`), filters `present_targets` keeping only targets NOT in `covered_ids` and whose URI prefix (before `"::"`, or whole string if no `"::"`) is NOT in `covered_uris`; returns sorted unique list (nesting <= 2).
5. **Top-Level Entrypoint** (`link_all`):
   - `link_all(spec_parts: &[Part], code_parts: &[Part], file_hashes: &HashMap<String, String>, ledger: &ScopeLedger, placeholder_prefixes: &[String]) -> LinkerOutput`:
   - Builds `index = build_path_index(ledger)` once, links every `spec` via `link_one_spec`, computes `present_targets` and `uncovered_targets`, and returns `LinkerOutput`.
   - Keep total functions strictly <= 15 (0 trivial wrappers; every function within Rust simplicity bounds `paths <= 10`, `nesting <= 3`, `lines <= 40`).

## Required Entrypoints
- `link_one_spec`
- `link_all`
