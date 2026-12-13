# core_verdict Specification

## Goal
Fail-closed, deterministic Rust Core verdict engine for `zhiyilink` (zero disk I/O, zero network, Rust `std` only).
Implements all 7 Core guarantees via `check_pre_gates` (own-output leak, rule provenance, closed coverage accounting) and 5 per-link correctness gates (`check_baseline_proof`, `check_unreadable`, `check_orphan`, `check_continuity`, `check_fingerprints`). `Clean` is emitted ONLY after passing every gate.

## Data Types (`型別.rs`, Rust `std` only, `#[derive(Debug, Clone, PartialEq, Eq)]`, and `Default` on `Summary`)
- `VerdictKind`: `Clean`, `Suspect`, `Orphan`, `Lost`, `Undecided`
- `Verdict`: `{ spec_id: String, kind: VerdictKind, reason: String, rule_id: String, detail_targets: Vec<String> }`
- `CoreError`: `OwnOutputLeaked(Vec<String>)`, `RuleProvenanceMismatch`, `CoverageMismatch`
- `TargetRecord`: `{ target_id: String, uri: String, kind: String, fingerprint: Option<String> }` (`kind` is `"symbol"` or `"file"`; `uri` is structured repo-relative path, no string splitting in Core)
- `LinkRecord`: `{ spec_id: String, spec_uri: String, status: String, rule_id: Option<String>, spec_hash: Option<String>, targets: Vec<TargetRecord>, missing_refs: Vec<String>, unresolved_refs: Vec<String> }`
- `Coverage`: `{ total_walked_files: usize, scanned_files: Vec<String>, ignored_other_files: Vec<String>, excluded_files: Vec<String>, unreadable_files: Vec<String> }`
- `Snapshot`: `{ rule_provenance: String, links: Vec<LinkRecord>, present_targets: Vec<String>, unreadable_targets: Vec<String>, coverage: Coverage }`
- `Summary`: `{ clean: usize, suspect: usize, orphan: usize, lost: usize, undecided: usize, added: usize, unlinked_specs: usize }`
- `CheckOutput`: `{ exit_code: i32, summary: Summary, added: Vec<String>, findings: Vec<Verdict> }`

## Requirements (EVERY function MUST stay <= 35 lines and <= 8 branches; wrap Rust params/return types in backticks in 設計.md)
1. **Primitives (`sorted_unique`, `is_valid_fingerprint`, `is_own_output_path`)**:
   - `sorted_unique(items: &[String]) -> Vec<String>`: clone, sort ascending, deduplicate.
   - `is_valid_fingerprint(fp: Option<&str>) -> bool`: `true` iff `fp` is `Some(s)` with `s.len() == 12` and every byte `b.is_ascii_hexdigit()`.
   - `is_own_output_path(path: &str) -> bool`: `path == ".zhiyilink.json" || path.ends_with("/.zhiyilink.json")`.
2. **Internal Core correctness gates (5 small pure functions + `decide_link`)**:
   - `check_baseline_proof(old: &LinkRecord) -> Option<Verdict>`:
     - If `old.status != "linked"` or `!is_valid_fingerprint(old.spec_hash.as_deref())` or `old.targets.is_empty()` or `!old.missing_refs.is_empty()` or `!old.unresolved_refs.is_empty()` → `Some(Undecided, "invalid_baseline_proof", "core.v1.proof_check", vec![])`.
     - If any target in `old.targets` fails `is_valid_fingerprint(t.fingerprint.as_deref())` → `Some(Undecided, "missing_baseline_target_fingerprint", "core.v1.proof_check", vec![])`.
     - Else `None`.
   - `check_unreadable(old: &LinkRecord, unreadable_targets: &[String]) -> Option<Verdict>`:
     - `hits`: sorted unique `t.target_id` in `old.targets` where `t.target_id` or `t.uri` is in `unreadable_targets`.
     - If `old.spec_id` or `old.spec_uri` is in `unreadable_targets`, or `!hits.is_empty()` → `Some(Undecided, "unreadable_endpoint", "core.v1.readability", hits)`.
     - Else `None`.
   - `check_orphan(old: &LinkRecord, cur: Option<&LinkRecord>, present_targets: &[String]) -> Option<Verdict>`:
     - Compute `missing`: sorted unique `t.target_id` in `old.targets` not in `present_targets`.
     - Single `match` selecting `Option<(&str, Vec<String>)>`: `(None, false)` → `Some(("orphan_both", missing))`; `(None, true)` → `Some(("orphan_spec", vec![]))`; `(Some(_), false)` → `Some(("orphan_target", missing))`; `(Some(c), true)` if `!c.missing_refs.is_empty()` → `Some(("orphan_missing_ref", sorted_unique(&c.missing_refs)))`; else `None`. Map once to `Verdict` (`Orphan`, `rule_id = "core.v1.existence"`).
   - `check_continuity(old: &LinkRecord, cur: &LinkRecord) -> Option<Verdict>`:
     - If `cur.status != "linked"` → `Some(Lost, format!("status_changed:{}->{}", old.status, cur.status), "core.v1.link_continuity", vec![])`.
     - Compare sorted unique `target_id` sets of `old.targets` and `cur.targets`; if different → `Some(Lost, "target_set_changed", "core.v1.link_continuity", sorted_symmetric_diff)`.
     - Else `None`.
   - `check_fingerprints(old: &LinkRecord, cur: &LinkRecord) -> Verdict`:
     - Use a single `match` / tuple selection and construct `Verdict` ONCE (<= 30 lines):
     - If `!cur.unresolved_refs.is_empty()` → `(Undecided, "unresolved_ref", "core.v1.resolution", sorted_unique(&cur.unresolved_refs))`.
     - Else if `!is_valid_fingerprint(cur.spec_hash.as_deref())` or any `cur.targets` fails `is_valid_fingerprint` → `(Undecided, "missing_current_fingerprint", "core.v1.proof_check", vec![])`.
     - Else `spec_changed = cur.spec_hash != old.spec_hash`; `changed` = sorted unique `target_id`s where `old` fingerprint != `cur` fingerprint:
       `(true, true)` → `(Suspect, "suspect_both", "core.v1.fingerprint", changed)`;
       `(true, false)` → `(Suspect, "suspect_spec", "core.v1.fingerprint", vec![])`;
       `(false, true)` → `(Suspect, "suspect_target", "core.v1.fingerprint", changed)`;
       `(false, false)` → `(Clean, "proven_clean", "core.v1.proven_clean", vec![])`.
   - `decide_link(old: LinkRecord, cur: Option<LinkRecord>, present_targets: &[String], unreadable_targets: &[String]) -> Verdict`:
     - Run `check_baseline_proof`, `check_unreadable`, `check_orphan`, unwrap `cur`, `check_continuity`, then `check_fingerprints`.
3. **Full snapshot check (`compute_added`, `check_pre_gates`, `core_check`)**:
   - `compute_added(baseline_links: &[LinkRecord], current_links: &[LinkRecord]) -> Vec<String>`: sorted unique `spec_id`s in `current_links` with `status == "linked"` that were NOT `"linked"` in `baseline_links`.
   - `check_pre_gates(baseline: &Snapshot, current: &Snapshot) -> Result<(), CoreError>`:
     - Pre-gate 1 (Own-output leak): sorted unique paths in `current.coverage.scanned_files` matching `is_own_output_path`; if non-empty → `Err(CoreError::OwnOutputLeaked(leaked))`.
     - Pre-gate 2 (Rule provenance): if `baseline.rule_provenance != current.rule_provenance` → `Err(CoreError::RuleProvenanceMismatch)`.
     - Pre-gate 3 (Closed coverage accounting): `let c = &current.coverage; if c.scanned_files.len() + c.ignored_other_files.len() + c.excluded_files.len() + c.unreadable_files.len() != c.total_walked_files { return Err(CoreError::CoverageMismatch); }`.
     - Else `Ok(())`.
   - `core_check(baseline: Snapshot, current: Snapshot) -> Result<CheckOutput, CoreError>`:
     - Call `check_pre_gates(&baseline, &current)?;` first!
     - Evaluate `decide_link` for every `old` in `baseline.links` with `old.status == "linked"`, accumulate `Summary::default()` counts (`clean`, `suspect`, `orphan`, `lost`, `undecided`), collect non-`Clean` verdicts into `findings` sorted by `spec_id`, compute `added = compute_added(&baseline.links, &current.links)`, set `summary.added = added.len()`, `summary.unlinked_specs = current.links.iter().filter(|l| l.status == "unlinked").count()`, `exit_code = i32::from(!findings.is_empty())`.

## Scope & Boundaries
- Pure logic only: zero disk I/O, zero subprocess, zero network, zero external crates (`std` only).
- Must satisfy 100% of `core_conformance.json`.
