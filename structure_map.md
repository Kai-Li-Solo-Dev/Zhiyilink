# zhiyilink Structure Map

> **One-line positioning**: Type-checker for Specs — deterministic, zero-LLM Spec ↔ Code drift checker.
> A fixed, fail-closed **Core** (`core_verdict`: proven-clean verdicts + closed coverage verification + evidence) surrounded by swappable **Adapters** (Scope, Readers, Linking, Identity, Guide) communicating through a language-neutral JSON contract.

## 0. Usage

- **Who:** developers (solo or teams) maintaining existing repositories whose specs are prose Markdown or config examples, plus their AI assistants. Downstream scripts and CI tools consume `zhiyilink`'s JSON output; `zhiyilink` is designed as a standalone tool serving developers and AI directly.
- **When / why:** after editing code or specs (locally, in pre-commit/CI, or before handing a change to an AI or human reviewer), to learn which spec↔code pairs may no longer agree — without reading the entire repository.
- **With what:** `zhiyilink scan|check|guide|clear <repo>` on a checkout. Input is in-scope repo files (plus optional external JSON Adapters). Output is text for humans, JSON for tools/AI, and deterministic exit codes (`0` = all proven clean, `1` = any non-clean verdict, `2` = cannot run diff: no baseline, rule provenance mismatch, coverage accounting mismatch, or leaked tool output).
- **Scale / bounds:** repos of 10–1,000+ spec and code files across any layout, writing style, or industry. Built-in readers cover Markdown, `.toml.example`, Python, Rust, and TOML; additional languages/formats plug in via built-in readers or the JSON Adapter contract.
- **What users & AI value (ranked):**
  1. Never told `clean` when it is not.
  2. Every finding is checkable: file, logical id, old/new hashes, old/new status, and the rule that decided it.
  3. Says plainly what it did not check or could not decide (closed file coverage + `undecided`).
  4. Same input gives the same output (deterministic; own outputs excluded).
  5. Fast, zero-setup single binary.
- **Out of scope (owned by other tools or by people):**
  - environment-variable / deployment-config drift (a separate problem/tool)
  - deciding which side is right, or why it drifted (the human or their AI assistant)
  - general cross-tool review-report formatting or checking (`zhiyilink` only emits its own clean, verifiable facts)
  - any LLM call inside `zhiyilink`
  - guessing unknown doc styles or indirect/transitive semantic drift (unknown shapes are reported as `undecided` or `unlinked`, never guessed into `clean`)

## 1. Reference Structure

| Our need | Reference | What we adopt | What we omit |
|---|---|---|---|
| Language-agnostic skeleton & locations | **SCIP** (`scip.proto`) | Separate `range` (anchor) vs `enclosing_range` (paste slice); anchor `role` (`def`/`ref`); omit raw `text` from index | Full cross-package type inference |
| Bidirectional drift & incremental recheck | **Doorstop** (Traceability) | **Suspect Link**: normalized dual-end fingerprint `sha256(" ".join(text.split()))[:12]` (`spec_hash`, `target` fingerprints) | Forcing specs to be rewritten as YAML files |
| Stable identity & paired diagnostics | **SARIF 2.1.0** | Strict separation of `logicalLocation` (identity key, immune to line shifts) vs `physicalLocation` (coordinates); `relatedLocations` for 1-to-N code slices | Full SARIF v2.1 envelope in v1 (add as exporter later) |
| Fail-closed single-binary CLI + adapters | **ripgrep / ruff / pre-commit** | Fixed Rust Core + single static binary (also distributable via PyPI/`maturin`) + language-neutral JSON Adapter contract | C-binding build complexity where pure-Rust parsers exist |
| Zero-friction onboarding | **TypeScript / Ruff** | Day-0 run with zero edits; high-value unlinked rules emit short Top-5 Fix Guides for human or user's AI | Built-in LLM guessing |

## 2. Current Structure
- **v0.1.0 (Python prototype — being retired)**: 10 Python units validated the concept on `encode/httpx` (400 ms, 14 guide items), `BurntSushi/ripgrep` (820 ms, 18 guide items), and `PyO3/pyo3` (6.7 s, 30 guide items — exceeded the 1s/20-item target on 400+ file repos, motivating the Rust migration).
- **v0.1.0 false-clean audit (Issue #8)** showed that Python `core_diff` defaulted unmatched states to `clean` (Cases B, C, D) and leaked `.zhiyilink.json` into subsequent scans (#7). Python `core_diff` is **retired** in v0.2 and replaced by `core_verdict` as the sole verdict engine.
- **v0.2 Rust Core (`rust_units/core_verdict/core_verdict.rs`)**: fail-closed Rust Core implementing all 7 guarantees (3 snapshot pre-gates via `check_pre_gates` + 5 per-link correctness gates), verified through Zhiyi (`KP1 → KP4`), `core_conformance.json`, and 10,000-iteration native Rust property fuzzing.
- **v0.2.2 Structural Hardening (3 seam fixes)**: (1) `scope_rust` enforces fail-closed `zhiyilink.toml` schema (`[scope]` primary, `[zhiyilink]` backward-compatible, or top-level known keys; unknown tables/keys return `Err("invalid_toml")`), (2) `path_resolver_rust` closes the `ScopeLedger` → `PathIndex` seam by indexing `ignored_other_files` and existing ancestor directories as `Excluded` (exact match, preserving `Missing` for nonexistent children), (3) `readers_rust` strips leading UTF-8 BOM in all 4 built-in parsers, adds a lexical brace counter (`rust_line_braces`) ignoring comments/strings/char literals while preserving lifetimes, and fails safe to EOF (`lines.len()`) on unbalanced braces instead of truncating to 1 line.
- **v0.2.3 Hardening & 三段式二分法 Boundary (Issues #27, #4, #5)**:
  - **Issue #27 (`readers_rust` — IN SCOPE)**: (a) `classify_backtick_token` rejects tokens containing whitespace, quotes, parentheses, URL schemes (`http://`, `https://`, `mailto:`), or consisting solely of `/` before classifying as `"path"`; (b) `rust_line_braces` / `parse_rust` extend lexical brace scanning to handle Rust raw strings (`r"..."`, `r#"..."#`, `br#"..."#`) and multi-line `/* ... */` block comments while preserving the EOF fail-safe on genuinely unbalanced braces; (c) `parse_markdown` updates `end_line` on closing fence lines (` ``` ` / `~~~`) so sections ending with a fenced code block are not off by 1.
  - **Issue #4 (`scope_rust` + `guide_rust` — IN SCOPE)**: applies the **三段式二分法** binary cut — `scope_rust` expands universal meta-file exclusion to case-insensitive `*license*` substring matching (catching files such as `COMMERCIAL-LICENSE.md`) and applies one doc-extension guard to all four meta names (`changelog`/`contributing`/`security` prefixes and `*license*`) so code/config files like `src/security.rs`, `changelog.rs`, or `license_check.rs` are never silently excluded, while `guide_rust` (`rank_candidates`) returns no candidates when more than 3 tie for the top score (an uninformative flat tie; the minimum score stays `> 0`) to keep `guide` a clean deterministic fact feed rather than guessing prose semantics in Rust; semantic triage of unlinked sections (real spec vs. marketing/legal prose) stays outside the system (AI Skill + Human).
  - **Upgrade note (rescan required)**: Markdown section `norm_hash` now covers fence delimiter lines, and the universal meta-file rules change which files are scanned, while `scope_defaults=v1` is intentionally unchanged. Existing `.zhiyilink.json` baselines therefore report `Suspect` for sections containing fenced code blocks after upgrading (fail-closed, never false-`Clean`); run `zhiyilink scan` once after upgrading to v0.2.5 (the first release that ships this hardening). Side effect: directives shown inside fenced examples (e.g. `<!-- @ignore -->` in a ```` ```markdown ```` block) no longer mark the enclosing section `non_binding`.
  - **Issue #5 (Spec file rename → `orphan_spec` + `added` — DEFERRED / BOUNDARY CLARIFIED)**: `core_verdict` stays strictly immutable and fail-closed (never auto-`Clean` on renamed specs); cross-scan `moved?` content-hash pairing remains deferred to v0.3 `identity_rust` as an advisory fact hint for external AI/Human confirmation.

## 3. Target Structure

Two-part architecture: a **Fixed Core** (`core_verdict`, zero I/O, compiled into a single static binary) surrounded by **Swappable Adapters** (built-in pure-Rust adapters + open JSON Adapter socket for any language).

### Responsibility Boundary: 三段式二分法 (System vs. Out-of-System [AI / Human])

`zhiyilink` enforces a strict binary cut between deterministic system facts and external semantic judgment:

1. **Inside System (Zero-LLM Deterministic Core & Adapters)**: 100% deterministic lexical/structural extraction, closed file coverage, fail-closed verdicts (`core_verdict`), and noise-filtered deterministic fact feeds (`guide_rust`, future `identity_rust` hints). Zero LLM calls, zero heuristic prose guessing, and no new Cargo dependencies.
2. **Outside System — AI (via Skill)**: Semantic triage (deciding which unlinked prose sections are real technical specs vs. marketing/legal text), interpreting cross-scan rename hints (`moved?`), and proposing concrete `@link` or `<!-- @ignore -->` edits.
3. **Outside System — Human**: Final intent confirmation — approving `@link` additions, `<!-- @ignore -->` markings, or baseline updates (`zhiyilink scan`).

### A. Fixed Core Layer (`core_verdict` — immutable; sole verdict engine; adapters cannot weaken it)

The Core answers one question and nothing else:

> **Since the baseline, is each spec↔code link still provably the same, and if not, what exactly is known about it?**

1. **Total verdicts.** Every baseline `linked` entry gets exactly one `Verdict { spec_id, kind, reason, rule_id, detail_targets }` where `spec_id` is the spec `Part.id` (`logical.fqn`), `kind` is a closed 5-state enum (`Clean`, `Suspect`, `Orphan`, `Lost`, `Undecided`), and `reason` is a fixed machine-readable string:
   - `Clean` (`"proven_clean"`) — provably unchanged
   - `Suspect` (`"suspect_spec"` / `"suspect_target"` / `"suspect_both"`) — both ends exist and still link, at least one fingerprint changed
   - `Orphan` (`"orphan_spec"` / `"orphan_target"` / `"orphan_both"` / `"orphan_missing_ref"`) — one or both linked ends disappeared, or the spec carries unresolved `missing_refs`
   - `Lost` (`"status_changed:<old>-><new>"` / `"target_set_changed"`) — both ends still exist, but they no longer link to the exact same target set
   - `Undecided` (`"invalid_baseline_proof"` / `"missing_baseline_target_fingerprint"` / `"missing_current_fingerprint"` / `"unreadable_endpoint"` / `"unresolved_ref"`) — Core cannot prove `Clean` (unreadable/oversized/binary file, missing fingerprint, or ambiguous/case-mismatched reference)
2. **Clean is proven, never defaulted.** `Clean` is emitted ONLY when: (a) neither endpoint is unreadable, (b) both ends exist, (c) `missing_refs` and `unresolved_refs` (`case_mismatch_refs`, `ambiguous_refs`, `shorthand_refs`) are empty, (d) status is still `linked`, (e) the target set is identical, (f) every target (symbol *and* referenced file via unified `TargetRecord`) has a valid 12-hex fingerprint, and (g) every fingerprint matches.
3. **Evidence on every non-clean verdict:** logical ids, old/new hashes, old/new status, missing/changed/unreadable targets, and the `rule_id` that decided it.
4. **Closed coverage accounting (Core-enforced pre-gate):**
   - File-level `Coverage` carries five disjoint file-level fields: `total_walked_files`, `scanned_files`, `ignored_other_files`, `excluded_files` (files only, each with rule reason), and `unreadable_files` (files only, each with error). `core_check` enforces `len(scanned_files) + len(ignored_other_files) + len(excluded_files) + len(unreadable_files) == total_walked_files`; any mismatch fails closed with `CoreError::CoverageMismatch` (`exit 2`).
   - Link-level counts live strictly in `Summary` (`clean`, `suspect`, `orphan`, `lost`, `undecided`, `added`, `unlinked_specs`), separate from file-level `Coverage`.
5. **Determinism & self-exclusion:** output depends only on in-scope repo files and config. `zhiyilink`'s own outputs (`.zhiyilink.json`) are never inputs; if leaked into `scanned_files`, Core refuses to diff (`CoreError::OwnOutputLeaked`, `exit 2`).
6. **Rule provenance:** baseline records a canonical `rule_provenance` digest computed by `scope_rust` (and passed into zero-I/O `core_verdict`) covering: (a) all active built-in module/rule-set versions, (b) every active external JSON Adapter's `name`, `version`, and executable SHA-256[:12] hash, (c) Scope universal-defaults version and default heading-role pattern version, and (d) the SHA-256[:12] hash of `zhiyilink.toml` (or `"default"` if absent). If `baseline.rule_provenance != current.rule_provenance`, Core refuses to diff (`CoreError::RuleProvenanceMismatch`, `exit 2`); upgrading from v0.1 to v0.2 intentionally requires a fresh `zhiyilink scan`. Determinism of external adapters is an adapter-contract obligation (v0.2 does not double-run plugins to detect non-determinism).
7. **Logical identity, never line numbers:** `Part.id` is strictly `logical.fqn` (structural parent first, then `#2`/`#3` ordinal on same-file collisions).

### B. Swappable Adapter Layer (3 Language-Neutral Bases around the Core)

The Adapter Layer translates any messy, multi-language filesystem into a deterministic, zero-blind-spot `Snapshot` for `core_verdict`. It is built on **3 language-neutral bases**:

1. **Base 1 — File Ledger (`Scope` Adapter)**:
   - Every walked file lands in exactly one closed bucket (`scanned_files`, `ignored_other_files`, `excluded_files`, `unreadable_files`) so Core's coverage pre-gate verifies zero silent drops.
   - Uses a standard `.gitignore` engine (Rust `ignore` crate, never ad-hoc `fnmatch`) + `zhiyilink.toml` (fail-closed schema: `[scope]` primary, `[zhiyilink]` legacy alias, or top-level known keys; any unknown table/key returns `Err("invalid_toml")`) + **strictly universal build/VCS/meta defaults** (`.git`, `node_modules`, `target`, `dist`, `build`, `__pycache__`, `.venv`, `.pytest_cache`, case-insensitive `*LICENSE*` substring match, `CHANGELOG*`, `CONTRIBUTING*`, `SECURITY*`, and `.zhiyilink.json` self-exclusion).
   - **No hardcoded repo conventions**: repo-specific folders (e.g. `tests`, `experiments`, `research`, `archive`, `examples`, `benches`, `units`, hidden `.*.md` notes) are configured per repository in `zhiyilink.toml` (`exclude_dirs`, `exclude_globs`), never hardcoded into universal defaults.
   - **Resilience & safety guards**: broken symlinks, `OSError`, symlinks escaping outside repo root (`realpath` check → `symlink_outside_repo`), oversized files (`max_file_bytes`, default 2 MB → `oversized`), and disguised binary files (null-byte check → `binary_file`) NEVER crash `scan`; all land in `unreadable_files` + `unreadable_targets`, so if a previously linked target later crosses the size/binary threshold or breaks, Core emits `Undecided (unreadable_endpoint)`, never `Orphan`.
   - Retains the index of excluded file paths, `ignored_other_files`, and existing ancestor directories so Base 3 distinguishes `excluded_refs` (exists on disk, non-target) from `missing_refs` (truly absent).

2. **Base 2 — Unified `Part` Contract (`Reader` Adapters + External JSON Socket)**:
   - Every built-in pure-Rust lightweight scanner (Markdown, `.toml.example`, Python, Rust, TOML — chosen for single-binary speed and zero heavy parser crates, with UTF-8 BOM stripping at parser entry, lexical brace scanning in `rust_line_braces` / `parse_rust` ignoring `//` line comments, multi-line `/* ... */` block comments, `"..."` strings, raw strings `r"..."`/`r#"..."#`/`br#"..."#`, and `'...'` char literals without breaking lifetimes, and fail-safe EOF range fallback on genuinely unbalanced braces so edits are never silently missed as `Clean`) and any external language reader (stdin/stdout JSON plugin declaring its `name` + `version`, with executable SHA-256[:12] hashed by `scope_rust`) emits the same uniform `Part`: logical `id` (`logical.fqn`, default by-path identity owned by `readers_rust` in v0.2), structured `uri`, physical `start_line`/`end_line` (for humans/AI only, never Core identity), `norm_hash` (UTF-8 BOM stripped + CRLF/trailing-whitespace normalized, preserving interior whitespace), and `anchors`.
   - **External adapter failure handling**: if an external stdin/stdout JSON Reader crashes, times out, or emits malformed/non-conforming JSON for a file, `readers_rust` records that file in `unreadable_files` + `unreadable_targets` (with error `"adapter_error"` / `"adapter_timeout"`), so Core emits `Undecided (unreadable_endpoint)` instead of crashing the run or emitting `Orphan`.
   - Markdown reader extracts backticked symbols/paths (`classify_backtick_token` rejects whitespace, quotes, parentheses, URL schemes `http://`/`https://`/`mailto:`, and slash-only tokens before classifying as `"path"`), inline links `[text](path#L42)` (stripping `#...` fragments), table links, and reference-style `[id]: path` definitions; `parse_markdown` updates `end_line` on closing fence lines (` ``` ` / `~~~`) so sections ending with fenced code blocks have accurate line spans.
   - **Deterministic non-binding rules (zero guessing)**: blocks are marked non-binding ONLY by explicit, deterministic rules: (a) fenced code blocks (skipped), (b) explicit `<!-- @ignore -->` directive, or (c) `section_role` heading classification (`reference` / `snapshot` on `##`/`###`/`####`) driven by configurable heading patterns in `zhiyilink.toml` (with a small versioned default list hashed into `rule_provenance`). Prose paragraphs are never heuristically guessed as "examples".

3. **Base 3 — Fact Resolution & Bidirectional Accounting (`Linking` + `Store` Adapters)**:
   - Path resolution order: (1) relative to the spec file's own directory (`./config.py`, `../../shared/types.py`), (2) repo-root exact path, (3) case-insensitive match → `case_mismatch_refs`, (4) unique basename match (multiple hits → `ambiguous_refs`), (5) multi-segment suffix-path match (e.g. `foo/bar.py` matching `a/b/foo/bar.py`) → `shorthand_refs`.
   - **Multi-way reference classification** (explicit Core interaction for every bucket):
     - `targets`: resolved symbols and fingerprinted `file_ref`s (unified `TargetRecord(target_id, uri, kind, fingerprint)`).
     - `missing_refs`: truly absent from the repository → passed to Core → `Orphan (orphan_missing_ref)`, never `Clean`.
     - `unresolved_refs` (`case_mismatch_refs`, `ambiguous_refs`, `shorthand_refs`): passed to Core → `Undecided (unresolved_ref)`, never `Clean`.
     - `excluded_refs`: verified to exist on disk in a Scope-excluded path → non-blocking diagnostic (not passed as `missing_refs`). If a previously linked target is later moved into an excluded path, it leaves `present_targets`, so Core emits `Orphan (orphan_target)` via `core.v1.existence` (consistent with Core never reading Scope state).
     - `placeholder_refs`: matches ONLY universal syntax shapes (`<var>/`, `{var}/`, `path/to/`) plus any repo-declared `placeholder_prefixes` in `zhiyilink.toml` → non-blocking diagnostic.
   - **Bidirectional facts (Code → Spec)**: `.zhiyilink.json` retains `present_targets` and emits uncovered code files/symbols (`uncovered_targets`) alongside structured `spec_uri` + `start_line`/`end_line`, with byte-deterministic sorted JSON serialization.

| Module | Decides | Built-in / External Rule Sets | May NOT |
|---|---|---|---|
| **Scope** | which files are inputs | `ignore` crate (`.gitignore`), universal build/VCS/meta excludes (incl. `*license*`), safety guards, `zhiyilink.toml` | drop files silently, hardcode repo conventions, or crash on bad files |
| **Readers** | how a file becomes `Part`s | Markdown, `.toml.example`, Python, Rust, TOML, plus external JSON readers | decide verdicts or guess non-normative prose |
| **Linking** | which targets & ref buckets a spec emits | `@link`, `qualified`, `colocated`, `unique`, `file_ref`, multi-way ref classifier | read `.zhiyilink.json` or omit target fingerprints silently |
| **Identity** *(v0.3 follow-up — Issue #5)* | cross-scan part hints (`moved?`, explicit `@id`) | v0.2 uses `by-path` identity inside `readers_rust`; cross-scan `moved?` content-hash pairing for renamed specs (`orphan_spec` + `added`) and `@id` are deferred to v0.3 `identity_rust` as advisory hints for AI/Human confirmation | turn an `orphan` into `clean` or weaken `core_verdict` (`moved?` is only a labelled hint) |
| **Guide** (satellite) | which unlinked rules & clean deterministic candidates to surface | normative, numeric-limit, noise-filtered Top-K candidate ranker (drops low-confidence / flat-tied junk candidates; delegates spec-vs-marketing semantic triage to AI Skill + Human) | affect `check` verdicts or guess prose semantics in Rust |

### Non-negotiable Invariants
- **Single gate for `clean`**: `core_verdict` is the sole verdict engine and remains strictly immutable; old Python `core_diff` is retired and never wired into v0.2 CLI.
- **No fingerprint, no clean**: every target (symbol or file) uses unified `TargetRecord(target_id, uri, kind, fingerprint)`; missing/invalid fingerprint always produces `Undecided`. Every `LinkRecord` carries structured `spec_uri`, `missing_refs`, and `unresolved_refs`; non-empty `missing_refs` or `unresolved_refs` can never be `Clean`.
- **Unreadable ≠ Orphan**: I/O errors, broken symlinks, oversized (>2MB) files, and disguised binaries on a linked endpoint produce `Undecided (unreadable_endpoint)`, never `Orphan`.
- **Closed coverage enforced in Core**: `core_check` rejects any snapshot whose file-level coverage buckets do not sum to `total_walked_files`.
- **No line numbers in identity**: `Part.id` is strictly `logical.fqn`.
- **Zero LLM inside `zhiyilink` & no new Cargo deps**: all system crates stay deterministic, offline, and restricted to the existing approved dependency set.
- **Conformance-locked**: `core_verdict` must pass 100% of `core_conformance.json` plus the 10,000-iteration proven-clean property fuzzer.

## 4. Units (v0.2 Rust Core + Adapter Target; v0.1 Python `core_diff` retired)
1. core_verdict (lang: rust | deps: none): Fail-closed Rust Core verdict engine and Snapshot contract in `rust_units/core_verdict/` implementing all 7 Core guarantees via `check_pre_gates` (own-output leak, rule provenance, closed coverage accounting) and 5 per-link correctness gates (baseline proof, unreadable endpoint, orphan/missing_refs, continuity, fingerprints/unresolved_refs); zero I/O, std only — **immutable (untouched in v0.2.3)**
2. scope_rust (lang: rust | deps: core_verdict): File Ledger Scope adapter using `ignore` crate (`.gitignore`), fail-closed `zhiyilink.toml` loader (`[scope]` / `[zhiyilink]` / top-level known keys; rejects unknown tables/keys), `rule_provenance` digest builder (module versions + external adapter binary SHA-256 + `zhiyilink.toml` hash), universal build/VCS/meta excludes (including case-insensitive `*license*` substring match), and resilience/safety guards (broken symlink, symlink escape, oversized, binary)
3. readers_rust (lang: rust | deps: core_verdict): Built-in pure-Rust Format Readers (Markdown, `.toml.example`, Python, Rust, TOML; owns v0.2 `by-path` logical identity, UTF-8 BOM stripping, hardened `classify_backtick_token` path filter, `rust_line_braces`/`parse_rust` lexical scanning for `//` comments, multi-line `/* ... */` block comments, strings, raw strings, and char literals with unbalanced-brace EOF fail-safe, and `parse_markdown` closing-fence `end_line` tracking) + external stdin/stdout JSON Reader socket (adapter crash/timeout/malformed output mapped to `unreadable_files`)
4. path_resolver_rust (lang: rust | deps: core_verdict, scope_rust): Pre-indexed O(1) path resolver and closed 5-bucket reference classifier (`PathIndex` + `classify_refs` -> sorted/deduped `RefBuckets`: `resolved`, `missing`, `unresolved`, `excluded`, `placeholder`) with relative-first normalization, repo-reality excluded-path detection (`excluded_files` + `ignored_other_files` + existing ancestor dirs), placeholder filtering, and fail-closed case/ambiguous/shorthand classification
5. linker_rust (lang: rust | deps: core_verdict, scope_rust, readers_rust, path_resolver_rust): Deterministic L0 Linker consuming `RefBuckets` for 5-tier spec-to-code matching (`explicit`, `qualified`, `colocated`, `unique`, `file_ref`) and bidirectional `present_targets` / `uncovered_targets` accounting
6. guide_rust (lang: rust | deps: core_verdict, linker_rust): Satellite Fix Guide ranker and renderer (normative/numeric-limit rule detection, deterministic low-confidence/flat-tie candidate filtering in `rank_candidates` as a clean fact feed for AI Skills + Human, compact Markdown output; never affects `check` verdicts and never guesses prose semantics in Rust)
7. cli_rust (lang: rust | deps: core_verdict, scope_rust, readers_rust, path_resolver_rust, linker_rust, guide_rust): Thin CLI & `.zhiyilink.json` Store shell (`scan`, `check`, `guide`, `clear`) routing all verdicts exclusively through `core_verdict` (compiled Rust binary cannot import legacy Python `core_diff`) with byte-deterministic JSON output and exit codes `0`/`1`/`2`

*(Legacy v0.1.0 Python units in `units/` are retained temporarily only as historical reference while v0.2 Rust units 2–6 are built; `core_verdict` itself is verified directly against `core_conformance.json` and the 10,000-iteration Rust property fuzzer, independent of legacy Python adapters. The entire legacy `units/` tree is deleted once `cli_rust` ships.)*
