# spec.md — cli_rust

## Goal
Thin CLI and `.zhiyilink.json` Store shell for `zhiyilink` v0.2 (`scan`, `check`, `guide`, `clear`).
Connects all 6 upstream Rust units (`core_verdict`, `scope_rust`, `readers_rust`, `path_resolver_rust`, `linker_rust`, `guide_rust`), routes 100% of verdicts exclusively through `core_verdict::core_check`, produces byte-deterministic sorted JSON, and returns deterministic exit codes (`0` = all proven clean, `1` = any non-clean verdict, `2` = cannot run diff / invalid args / pre-gate error).

## Scope
- Pure Rust using `std` + approved crate `serde_json` (from `rust_units/套件/`).
- Upstream types and functions ALREADY inlined by Zhiyi (NEVER redeclare ANY of these in `型別.rs` and NEVER write `use crate::...`):
  - From `core_verdict`: `VerdictKind { Clean, Suspect, Orphan, Lost, Undecided }`, `Verdict { spec_id: String, kind: VerdictKind, reason: String, rule_id: String, detail_targets: Vec<String> }`, `CoreError { OwnOutputLeaked(Vec<String>), RuleProvenanceMismatch, CoverageMismatch }`, `TargetRecord { target_id: String, uri: String, kind: String, fingerprint: Option<String> }`, `LinkRecord { spec_id: String, spec_uri: String, status: String, rule_id: Option<String>, spec_hash: Option<String>, targets: Vec<TargetRecord>, missing_refs: Vec<String>, unresolved_refs: Vec<String> }`, `Coverage { total_walked_files: usize, scanned_files: Vec<String>, ignored_other_files: Vec<String>, excluded_files: Vec<String>, unreadable_files: Vec<String> }`, `Snapshot { rule_provenance: String, links: Vec<LinkRecord>, present_targets: Vec<String>, unreadable_targets: Vec<String>, coverage: Coverage }`, `Summary { clean: usize, suspect: usize, orphan: usize, lost: usize, undecided: usize, added: usize, unlinked_specs: usize }`, `CheckOutput { exit_code: i32, summary: Summary, added: Vec<String>, findings: Vec<Verdict> }`, `core_check(Snapshot, Snapshot) -> Result<CheckOutput, CoreError>`.
  - From `scope_rust`: `ScopeConfig { placeholder_prefixes: Vec<String>, .. }`, `FileEntry { uri: String, reason: String }`, `ScopeLedger { scanned_files: Vec<String>, spec_files: Vec<String>, code_files: Vec<String>, ignored_other_files: Vec<String>, excluded_files: Vec<FileEntry>, unreadable_files: Vec<FileEntry>, excluded_dirs: Vec<String>, total_walked_files: usize, rule_provenance: String }`, `load_scope_config(&str) -> Result<ScopeConfig, String>`, `walk_repo_scope(&str) -> Result<ScopeLedger, String>`.
  - From `readers_rust`: `PartSide`, `SectionRole`, `Part`, `norm_hash(&str) -> String`, `parse_markdown(&str, &str) -> Vec<Part>`, `parse_toml_file(&str, &str, PartSide) -> Vec<Part>`, `parse_python(&str, &str) -> Vec<Part>`, `parse_rust(&str, &str) -> Vec<Part>`.
  - From `linker_rust`: `LinkerOutput { links, present_targets, uncovered_targets, excluded_refs, placeholder_refs }`, `link_all(&[Part], &[Part], &HashMap<String, String>, &ScopeLedger, &[String]) -> LinkerOutput`.
  - From `guide_rust`: `GuideCandidate`, `GuideItem`, `build_guide_items(&[Part], &[LinkRecord], &[Part], &HashMap<String, String>, bool, usize) -> Vec<GuideItem>`, `render_fix_guide(&str, &[GuideItem], usize) -> String`.
- `型別.rs` MUST ONLY declare `CliArgs`, `CliResult`, and `ScanBundle` (NEVER write `use std::collections::HashMap;` in `型別.rs` because `HashMap` is already imported by upstream `path_resolver_rust/型別.rs`; only `use serde_json::{json, Value};` if needed). `CliArgs` and `CliResult` derive `Debug, Clone, PartialEq, Eq, Default`; `ScanBundle` derives `Debug, Clone, PartialEq, Eq` (NOT `Default`):
  - `CliArgs { pub command: String, pub repo: String, pub as_json: bool, pub include_all: bool, pub top_k: usize, pub max_items: usize }`
  - `CliResult { pub exit_code: i32, pub output: String }`
  - `ScanBundle { pub snapshot: Snapshot, pub spec_parts: Vec<Part>, pub code_parts: Vec<Part>, pub spec_texts: HashMap<String, String>, pub uncovered_targets: Vec<String>, pub excluded_refs: Vec<String>, pub placeholder_refs: Vec<String> }`
- In `cases_*.json`, construct literal structs directly (never call helper functions inside case expressions; never use `..Default::default()` on `Snapshot`, `LinkRecord`, `Coverage`, `CheckOutput`, `Verdict`, `TargetRecord`, or `ScanBundle` since they do not derive `Default`).
- Keep total functions strictly <= 18 (0 trivial wrappers; every function within Rust simplicity bounds `paths <= 10`, `nesting <= 3`, `lines <= 40`).

## Requirements
1. **CLI Argument Parsing** (`parse_cli_args`):
   - `parse_cli_args(args: &[String]) -> Result<CliArgs, String>`:
   - Expects `args[0]` to be one of `"scan"`, `"check"`, `"guide"`, `"clear"` (else `Err("usage: zhiyilink <scan|check|guide|clear> [repo] [--json] [--all] [--top-k N] [--max-items N]")`).
   - Supports optional positional `repo` (default `"."`), `--json`, `--all`, `--top-k N` (default `5`), `--max-items N` (default `20`). Rejects unknown flags or invalid numbers with `Err(...)`.
2. **Byte-Deterministic JSON Store** (`snapshot_to_json`, `snapshot_from_json`, `save_snapshot`, `load_snapshot`):
   - `snapshot_to_json(snap: &Snapshot, uncovered_targets: &[String], excluded_refs: &[String], placeholder_refs: &[String]) -> String`: serializes `Snapshot` + bidirectional/diagnostic arrays into deterministic pretty-printed JSON with `"schema_version": "2.0"` using `serde_json::json!` and `serde_json::to_string_pretty`.
   - `snapshot_from_json(raw: &str) -> Result<Snapshot, String>`: parses v2.0 `.zhiyilink.json` back into `Snapshot`; fails closed with `Err("invalid_baseline_json")` if malformed, wrong schema version, or missing required fields.
   - `save_snapshot(repo: &str, json_text: &str) -> Result<String, String>`: writes `{repo}/.zhiyilink.json` and returns the written path string.
   - `load_snapshot(repo: &str) -> Result<Snapshot, String>`: reads `{repo}/.zhiyilink.json` (returning `Err("no_baseline")` if absent) and parses via `snapshot_from_json`.
3. **Live Repository Scan Orchestration** (`collect_repo_snapshot`):
   - `collect_repo_snapshot(repo: &str) -> Result<ScanBundle, String>`: calls `load_scope_config(repo)` and `walk_repo_scope(repo)`, parses all `spec_files` (`.md`, `.toml`) and `code_files` (`.py`, `.rs`, `.toml`) collecting `file_hashes` (`norm_hash`) and `spec_texts`, calls `link_all(...)`, and returns `ScanBundle`.
4. **Check Output Formatting** (`format_check_text`, `format_check_json`):
   - `format_check_text(repo: &str, out: &CheckOutput) -> String`: concise human summary showing repo, exit code, summary counts (`clean`, `suspect`, `orphan`, `lost`, `undecided`, `added`, `unlinked_specs`), and each non-clean finding (`spec_id`, `kind`, `reason`, `rule_id`).
   - `format_check_json(repo: &str, out: &CheckOutput) -> String`: pretty-printed JSON with `"repo"`, `"exit_code"`, `"counts"` (`clean`, `suspect`, `orphan`, `lost`, `undecided`, `added`, `unlinked_specs`), `"added"`, and `"findings"`.
5. **Subcommand Execution & Exit-Code Contract** (`cmd_scan`, `cmd_check`, `cmd_guide`, `cmd_clear`, `run_cli`):
   - `cmd_scan(repo: &str) -> CliResult`: scans repo, writes `.zhiyilink.json`, returns `exit_code = 0` (or `2` on I/O/scope error).
   - `cmd_check(repo: &str, as_json: bool) -> CliResult`: loads baseline via `load_snapshot`, scans current repo via `collect_repo_snapshot`, calls `core_check(baseline, current.snapshot)`, and formats output; returns `out.exit_code` (`0` or `1`) on `Ok(out)` and `2` on any `Err` (missing baseline, invalid JSON, or `CoreError` pre-gate failure).
   - `cmd_guide(repo: &str, include_all: bool, top_k: usize, max_items: usize) -> CliResult`: scans repo, calls `build_guide_items` + `render_fix_guide`, returns `exit_code = 0` (or `2` on error).
   - `cmd_clear(repo: &str) -> CliResult`: deletes `{repo}/.zhiyilink.json` if it exists, returns `exit_code = 0` (or `2` on error).
   - `run_cli(args: &[String]) -> CliResult`: parses via `parse_cli_args` and dispatches to the 4 subcommands; returns `exit_code = 2` on parse error.

## Required Entrypoints
- `parse_cli_args`
- `run_cli`
