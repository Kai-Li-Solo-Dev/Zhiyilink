# spec.md — guide_rust

## Goal
Satellite Fix Guide ranker and Markdown renderer for `zhiyilink` v0.2.
Detects high-value unlinked spec rules (Chinese & English normative rules and numeric limits), ranks Top-K code candidates with context-weighted token/prefix/literal scoring while suppressing uninformative wide top-rank ties, and renders a compact Markdown Fix Guide as a clean deterministic fact feed for external AI Skills and humans (never guessing prose semantics in Rust and never affecting `check` verdicts).

## Scope
- Pure Rust (`std` only; zero external crates, zero filesystem I/O).
- Upstream types and functions ALREADY inlined by Zhiyi (NEVER redeclare ANY of these in `型別.rs` and NEVER write `use crate::...`):
  - From `core_verdict`: `TargetRecord`, `LinkRecord { spec_id: String, spec_uri: String, status: String, rule_id: Option<String>, spec_hash: Option<String>, targets: Vec<TargetRecord>, missing_refs: Vec<String>, unresolved_refs: Vec<String> }`, `sorted_unique(&[String]) -> Vec<String>`.
  - From `readers_rust` (via `linker_rust`): `PartSide`, `SectionRole`, `Part { id: String, uri: String, side: PartSide, start_line: usize, end_line: usize, norm_hash: String, section_role: SectionRole, symbols: Vec<String>, literals: Vec<String>, paths: Vec<String>, explicit_links: Vec<String> }`.
- `型別.rs` MUST ONLY declare `GuideCandidate` and `GuideItem` (both `#[derive(Debug, Clone, Default, PartialEq, Eq)]` with `use std::collections::{HashMap, HashSet};`):
  - `GuideCandidate { pub fqn: String, pub uri: String, pub line: usize, pub score: usize }`
  - `GuideItem { pub spec_id: String, pub spec_uri: String, pub start_line: usize, pub signals: Vec<String>, pub preview: String, pub candidates: Vec<GuideCandidate> }`
- In `cases_*.json`, construct literal structs directly (`Part { ..Default::default() }`, `LinkRecord { ... }`, `GuideCandidate { ... }`, `GuideItem { ... }`, `Vec::<String>::new()` for empty expected `Vec<String>`, `Vec::<GuideCandidate>::new()` for empty expected `Vec<GuideCandidate>`); NEVER call helper functions inside `cases_*.json`.
- Keep total functions strictly <= 14 (0 trivial wrappers; every function within Rust simplicity bounds `paths <= 10`, `nesting <= 3`, `lines <= 40`).

## Requirements
1. **Rule Signal Detection** (`strip_urls`, `has_normative_signal`, `has_numeric_limit`, `classify_guide_signals`):
   - `strip_urls(text: &str) -> String`: drops whitespace-delimited tokens starting with `"http://"` or `"https://"` and joins remaining tokens with `" "`.
   - `has_normative_signal(text: &str) -> bool`: on URL-stripped text, returns `true` if it contains any Chinese normative keyword (`"必須"`, `"禁止"`, `"不可"`, `"不得"`, `"一律"`, `"超過"`, `"上限"`, `"下限"`, `"預設"`) OR any case-insensitive English normative keyword (`"must not"`, `"forbidden"`, `"must"`, `"shall"`, `"never"`, `"always"`, `"required"`, `"default"`, `"limit"`, `"timeout"`, `"at most"`, `"at least"`, `"up to"`).
   - `has_numeric_limit(text: &str) -> bool`: on URL-stripped text, returns `true` if any ASCII digit run is followed (after optional spaces) by a concrete unit (`"分鐘"`, `"小時"`, `"行"`, `"次"`, `"秒"`, `"天"`, `"處"`, `"個"`, `"%"`, or case-insensitive ASCII unit `"ms"`, `"sec"`, `"seconds"`, `"min"`, `"minutes"`, `"hours"`, `"days"`, `"mb"`, `"mib"`, `"kb"`, `"gb"`, `"bytes"`, `"retries"` not followed by another ASCII letter).
   - `classify_guide_signals(text: &str, include_all: bool) -> Vec<String>`: returns signals in order (`"normative_rule"` if `has_normative_signal`, `"numeric_limit"` if `has_numeric_limit`); if neither matches and `include_all` is `true`, returns `vec!["unlinked"]`; otherwise empty.
2. **Bilingual Tokenization & Prefix Stems** (`tokenize_text`, `prefix_stems`):
   - `tokenize_text(text: &str) -> Vec<String>`: extracts lowercase ASCII tokens of length >= 3 (splitting snake_case and camelCase boundaries) plus overlapping 2-char CJK bigrams (`'\u{4e00}'..='\u{9fff}'`), removes common stopwords (`"the"`, `"and"`, `"for"`, `"with"`, `"this"`, `"that"`, `"from"`, `"not"`, `"file"`, `"path"`, `"text"`, `"data"`, `"true"`, `"false"`, `"none"`, `"return"`, `"readme"`, `"docs"`, `"guide"`), and returns `sorted_unique`.
   - `prefix_stems(tokens: &[String]) -> Vec<String>`: returns `sorted_unique` of 4-byte prefixes (`&t[..4]`) for ASCII tokens with `len >= 4`.
3. **Context-Weighted Candidate Scoring & Ranking** (`score_code_part`, `rank_candidates`):
   - `score_code_part(spec_tokens: &[String], ctx_tokens: &[String], ctx_prefixes: &[String], spec_literals: &[String], part: &Part) -> usize`:
     - Builds code tokens via `tokenize_text(&format!("{} {} {}", part.id, part.uri, part.symbols.join(" ")))` and code prefixes via `prefix_stems(&code_tokens)`.
     - Computes `4 * overlap(spec_tokens, code_tokens) + 5 * overlap(ctx_tokens, code_tokens) + 3 * overlap(ctx_prefixes, code_prefixes) + 2 * overlap(spec_literals \ {"0","1","2"}, part.literals)`.
   - `rank_candidates(spec_part: &Part, spec_text: &str, code_parts: &[Part], top_k: usize) -> Vec<GuideCandidate>`:
     - Builds `spec_tokens = tokenize_text(spec_text)`, `ctx_tokens = tokenize_text(&format!("{} {}", spec_part.id, spec_part.uri))`, `ctx_prefixes = prefix_stems(&ctx_tokens)`.
     - Scores each `part` in `code_parts`, keeps `score > 0` (effective minimum score `2` for a non-trivial literal match and `4` for a single token match, preserving valid small-score matches), and sorts by `(-score, fqn)`.
     - **Wide top-rank flat-tie suppression**: if `scored` is non-empty, counts `top_tied` = number of candidates sharing `scored[0].score` (the highest score). If `top_tied > 3`, drops the uninformative flat tie and returns `Vec::new()` instead of truncating arbitrarily by alphabetical FQN. Legitimate small ties of `2` or `3` symbols (e.g., paired `encode`/`decode` or `read`/`write` symbols) and clear winners (`top_tied <= 3`) are preserved.
     - Otherwise truncates to `top_k.max(1)` items (`GuideCandidate { fqn: part.id, uri: part.uri, line: part.start_line, score }`).
4. **Unlinked Guide Item Construction** (`build_guide_items`):
   - `build_guide_items(spec_parts: &[Part], links: &[LinkRecord], code_parts: &[Part], spec_texts: &HashMap<String, String>, include_all: bool, top_k: usize) -> Vec<GuideItem>`:
     - Collects `unlinked_ids` from `links` where `status == "unlinked"`.
     - For each `spec` in `spec_parts` whose `id` is in `unlinked_ids`: looks up `text = spec_texts.get(&spec.id)` (default `""`), computes `signals = classify_guide_signals(text, include_all)`, skips if `signals.is_empty()`, computes `candidates = rank_candidates(spec, text, code_parts, top_k)`, builds a compact single-line `preview` (whitespace collapsed, truncated at 160 chars with `"..."`), and emits `GuideItem`.
5. **Compact Markdown Fix Guide Renderer** (`render_fix_guide`):
   - `render_fix_guide(repo_name: &str, items: &[GuideItem], max_items: usize) -> String`:
     - Emits `# Fix Guide: {repo_name}` header and summary count.
     - If `items.is_empty()`, appends `"No unlinked high-value rules found."`.
     - Otherwise renders up to `limit = if max_items == 0 { items.len() } else { max_items.min(items.len()) }` numbered items showing `spec_id`, `spec_uri:L{start_line}`, `[signals]`, `> preview`, and each candidate (`- \`fqn\` — \`uri:L{line}\` (score N)`) or `*(none — likely policy/doc-only -> consider \`<!-- @ignore -->\`)*`. If `items.len() > limit`, appends `"\n... and {} more items."`.

## Required Entrypoints
- `build_guide_items`
- `render_fix_guide`
