# Unit: scope_rust

## Goal
Implement Base 1 of the v0.2 Swappable Adapter Layer: the **File Ledger Scope Adapter** (`scope_rust`) in Rust. It translates a repository directory and optional `zhiyilink.toml` into a deterministic, closed-coverage `ScopeLedger` and `rule_provenance` digest for `core_verdict`, using the `ignore` crate (`.gitignore`), `toml` crate (`zhiyilink.toml`), and `sha2` crate (SHA-256[:12] digests), with zero silent file drops and full resilience against broken symlinks, escaping symlinks, oversized files, and disguised binaries.

## Requirements

### REQ-1: Universal Defaults & `zhiyilink.toml` Loader (`load_scope_config`)
- Load optional `<root_dir>/zhiyilink.toml` via `toml::Value` (if absent, return defaults with `config_hash = "default"`). If present, compute `config_hash = sha256_hex12(raw_bytes)`. If malformed TOML or schema violation, return `Err("invalid_toml")`.
- Universal defaults (strictly build/VCS/meta only — NEVER hardcode repo conventions like `tests`, `experiments`, `archive`, `examples`, `benches`, `units`, or hidden `.*.md`):
  - `universal_exclude_dirs`: `[".git", "node_modules", "target", "dist", "build", "__pycache__", ".venv", ".pytest_cache"]`
  - `universal_meta_files` (case-insensitive basename):
    - Name match: lowercase basename starts with `"changelog"`, `"contributing"`, or `"security"`, OR contains `"license"`.
    - Code/config safety guard (applies to ALL four names, v0.2.3): a name match is excluded only if the suffix after the last `.` (`lower.rsplit_once('.').map(|(_, e)| e)`) is `None` (extensionless), in `["md", "txt", "rst", "adoc", "mit", "apache", "gpl", "bsd", "isc"]`, OR non-empty all ASCII digits (`!e.is_empty() && e.bytes().all(|b| b.is_ascii_digit())`, covering versioned license names such as `LICENSE-APACHE-2.0`, `LICENSE-GPL-3.0`, `LICENSE.MIT`). Real code/config files whose names match (e.g. `src/license_check.rs`, `license_validator.py`, `license.toml`, `license.toml.example`, `src/security.rs`, `security_policy.py`, `changelog.rs`, `contributing_guide.py`) MUST NOT be excluded by this universal meta rule.
  - Own output file `".zhiyilink.json"` is ALWAYS excluded with reason `"own_output"` and must NEVER appear in `scanned_files`.
- Configurable `zhiyilink.toml` fields (fail-closed schema: read from `[scope]` sole top-level table, `[zhiyilink]` backward-compatible sole top-level table, or top-level known keys; empty file is valid; any unknown top-level table/key, both `[scope]` and `[zhiyilink]` together, non-table `[scope]`/`[zhiyilink]`, or any unknown key inside the table MUST fail closed with `Err("invalid_toml")`):
  - `spec_globs: Vec<String>` (default: `["*.md", "docs/**/*.md", "*.toml.example"]`)
  - `exclude_dirs: Vec<String>` (default: `[]`, repo-specific directory names)
  - `exclude_globs: Vec<String>` (default: `[]`, repo-specific glob patterns such as `".*.md"`, `"tests/**"`)
  - `exclude_files: Vec<String>` (default: `[]`, exact basenames)
  - `placeholder_prefixes: Vec<String>` (default: `[]`, passed through for Base 3)
  - `max_depth: usize` (default: `8`)
  - `max_file_bytes: u64` (default: `2_097_152`, 2 MB)
  - `extra_code_extensions: Vec<String>` (default: `[]`, e.g. extensions handled by external JSON readers)

### REQ-2: Deterministic SHA-256[:12] & `rule_provenance` Digest (`sha256_hex12`, `hash_file_sha12`, `compute_rule_provenance`)
- `sha256_hex12(bytes: &[u8]) -> String`: compute SHA-256 via `sha2::Sha256` and return the first 12 lowercase hex characters.
- `hash_file_sha12(path: &str) -> Result<String, String>`: read file bytes and return `sha256_hex12(&bytes)`, or `Err` if unreadable.
- `compute_rule_provenance(config_hash: &str, module_versions: &[(String, String)], external_adapters: &[AdapterProvenance]) -> String`:
  - Build a deterministic canonical representation sorting `module_versions` by module name and `external_adapters` by adapter name, combining:
    - Scope defaults version (`"scope_defaults=v1"`)
    - Default heading-role pattern version (`"heading_roles=v1"`)
    - Config hash (`"config=<config_hash>"`)
    - Sorted `"mod:<name>=<version>"` entries
    - Sorted `"ext:<name>=<version>@<exec_sha12>"` entries
  - Return `sha256_hex12(canonical.as_bytes())`.
  - Provenance stability note (v0.2.3): `compute_rule_provenance` embeds `"scope_defaults=v1"` and `"heading_roles=v1"` directly, and `walk_repo_scope` calls it with `&[]` for `module_versions` (forwarded unchanged by `cli_rust`). `"scope_defaults=v1"` is intentionally kept unchanged in v0.2.3 so `cases_compute_rule_provenance.json`, `cases_walk_repo_scope.json`, and existing v0.2.x `cli_rust` baselines are not broken unexpectedly.

### REQ-3: Exclusion & File-Kind Classification (`match_glob`, `is_universal_meta_file`, `matches_exclude_rule`, `classify_file_kind`)
- All relative paths are normalized POSIX paths (`/`-separated, no leading `./`).
- `match_glob(pattern: &str, path: &str) -> bool`: deterministic glob matching supporting `*` (matches within or across segments depending on pattern: if pattern contains no `/`, match against basename OR full path; if pattern contains `**/`, also match zero intermediate directories so `docs/**/*.md` matches `docs/a.md` and `docs/x/y.md`; `?` matches single non-`/` char).
- `is_universal_meta_file(basename: &str) -> bool`:
  - Lowercases `basename` to `lower`.
  - Returns `false` unless `lower` starts with `"changelog"`, `"contributing"`, or `"security"`, or contains `"license"`.
  - Inspects the suffix after the last `.` via `lower.rsplit_once('.').map(|(_, e)| e)`:
    - Returns `true` if `None` (extensionless), OR if `e` is in `["md", "txt", "rst", "adoc", "mit", "apache", "gpl", "bsd", "isc"]`, OR if `!e.is_empty() && e.bytes().all(|b| b.is_ascii_digit())` (covering dotted version suffixes like `LICENSE-APACHE-2.0`, `LICENSE-GPL-3.0`, `LICENSE.MIT`).
  - Returns `false` for all other files, including code/config files whose names match (such as `license_check.rs`, `license_validator.py`, `license.toml`, `license.toml.example`, `security.rs`, `security_policy.py`, `changelog.rs`, `contributing_guide.py`).
- `matches_exclude_rule(rel_path: &str, config: &ScopeConfig) -> Option<String>`:
  - Returns exact exclusion reason in priority order:
    1. Basename == `".zhiyilink.json"` → `Some("own_output")`
    2. Any path segment in universal exclude dirs → `Some("universal_exclude_dir")`
    3. Any path segment in `config.exclude_dirs` → `Some("config_exclude_dir")`
    4. `is_universal_meta_file(basename)` is `true` → `Some("universal_meta_file")`
    5. Exact basename in `config.exclude_files` → `Some("config_exclude_file")`
    6. `rel_path.split('/').count() > config.max_depth` → `Some("max_depth")`
    7. Matches any pattern in `config.exclude_globs` → `Some("config_exclude_glob")`
    8. Otherwise `None`.
- `classify_file_kind(rel_path: &str, config: &ScopeConfig) -> FileKind`:
  - `FileKind::Spec` if `rel_path` matches any pattern in `config.spec_globs` (spec takes precedence over code).
  - `FileKind::Code` if extension is `.py`, `.rs`, basename is `pyproject.toml` or `Cargo.toml`, or extension matches `config.extra_code_extensions`.
  - `FileKind::Other` otherwise.

### REQ-4: Resilience & Safety Guards (`inspect_file_safety`)
- Given `repo_root_canon: &Path`, `abs_path: &Path`, `max_file_bytes: u64`, NEVER panic or crash:
  1. Call `std::fs::symlink_metadata(abs_path)`; on error return `Err("io_error")`.
  2. If symlink: call `std::fs::canonicalize(abs_path)`:
     - On error → `Err("broken_symlink")`.
     - If canonical path does NOT start with `repo_root_canon` → `Err("symlink_outside_repo")`.
  3. Call `std::fs::metadata(abs_path)` to check file size:
     - On error → `Err("io_error")`.
     - If `meta.len() > max_file_bytes` → `Err("oversized")`.
  4. Read up to first 8,192 bytes of the file:
     - On error → `Err("io_error")`.
     - If any byte is `0u8` (null byte) → `Err("binary_file")`.
  5. Otherwise return `Ok(())`.

### REQ-5: Closed File Ledger Walker (`walk_repo_scope`)
- Walk `root_dir` deterministically using an explicit directory stack (`std::fs::read_dir`, so hidden files like `.*.md` and broken symlinks are accounted for in the ledger rather than silently dropped) plus `ignore::gitignore::GitignoreBuilder` from the `ignore` crate loaded from `<root_dir>/.gitignore` (if present).
- Prune directories that are in universal exclude dirs (`.git`, `node_modules`, `target`, `dist`, `build`, `__pycache__`, `.venv`, `.pytest_cache`) or `config.exclude_dirs` so large build/VCS trees are never traversed; record pruned directory paths in `excluded_dirs` (sorted) so Base 3 can still identify `excluded_refs`.
- For every walked file (including broken symlinks encountered as entries), place its normalized POSIX `rel_path` into **exactly one** of four disjoint buckets:
  1. If matched by `.gitignore` → `excluded_files` with reason `"gitignore"`.
  2. Else if `matches_exclude_rule` returns `Some(reason)` → `excluded_files` with that `reason`.
  3. Else if `classify_file_kind` returns `FileKind::Other` → `ignored_other_files`.
  4. Else (`Spec` or `Code`): run `inspect_file_safety`:
     - On `Err(err_code)` → `unreadable_files` with `err_code`.
     - On `Ok(())` → `scanned_files` (and also add to `spec_files` or `code_files`).
- Sort every output list deterministically by `uri` (POSIX path).
- **Closed Coverage Invariant**: `total_walked_files == scanned_files.len() + ignored_other_files.len() + excluded_files.len() + unreadable_files.len()`, and `.zhiyilink.json` NEVER appears in `scanned_files`.

## Scope
- Pure Rust using `std` + approved crates `ignore`, `toml`, `sha2` (from `rust_units/套件/`).
- No verdict logic (verdicts belong exclusively to `core_verdict`).
- No file content parsing (parsing belongs to `readers_rust`).
- Keep every function within Rust simplicity bounds (paths ≤ 10, nesting ≤ 3, lines ≤ 40).
