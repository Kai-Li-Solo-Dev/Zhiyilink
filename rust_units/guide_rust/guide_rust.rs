use std::default::Default;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerdictKind {
    Clean,
    Suspect,
    Orphan,
    Lost,
    Undecided,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub spec_id: String,
    pub kind: VerdictKind,
    pub reason: String,
    pub rule_id: String,
    pub detail_targets: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    OwnOutputLeaked(Vec<String>),
    RuleProvenanceMismatch,
    CoverageMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetRecord {
    pub target_id: String,
    pub uri: String,
    pub kind: String,
    pub fingerprint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkRecord {
    pub spec_id: String,
    pub spec_uri: String,
    pub status: String,
    pub rule_id: Option<String>,
    pub spec_hash: Option<String>,
    pub targets: Vec<TargetRecord>,
    pub missing_refs: Vec<String>,
    pub unresolved_refs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coverage {
    pub total_walked_files: usize,
    pub scanned_files: Vec<String>,
    pub ignored_other_files: Vec<String>,
    pub excluded_files: Vec<String>,
    pub unreadable_files: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub rule_provenance: String,
    pub links: Vec<LinkRecord>,
    pub present_targets: Vec<String>,
    pub unreadable_targets: Vec<String>,
    pub coverage: Coverage,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Summary {
    pub clean: usize,
    pub suspect: usize,
    pub orphan: usize,
    pub lost: usize,
    pub undecided: usize,
    pub added: usize,
    pub unlinked_specs: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckOutput {
    pub exit_code: i32,
    pub summary: Summary,
    pub added: Vec<String>,
    pub findings: Vec<Verdict>,
}

use std::path::Path;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScopeConfig {
    pub spec_globs: Vec<String>,
    pub exclude_dirs: Vec<String>,
    pub exclude_globs: Vec<String>,
    pub exclude_files: Vec<String>,
    pub placeholder_prefixes: Vec<String>,
    pub max_depth: usize,
    pub max_file_bytes: u64,
    pub extra_code_extensions: Vec<String>,
    pub config_hash: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Spec,
    Code,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    pub uri: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScopeLedger {
    pub scanned_files: Vec<String>,
    pub spec_files: Vec<String>,
    pub code_files: Vec<String>,
    pub ignored_other_files: Vec<String>,
    pub excluded_files: Vec<FileEntry>,
    pub unreadable_files: Vec<FileEntry>,
    pub excluded_dirs: Vec<String>,
    pub total_walked_files: usize,
    pub rule_provenance: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterProvenance {
    pub name: String,
    pub version: String,
    pub exec_sha12: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PartSide {
    #[default]
    Spec,
    Code,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SectionRole {
    #[default]
    Active,
    Reference,
    Snapshot,
    Ignored,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Part {
    pub id: String,
    pub uri: String,
    pub side: PartSide,
    pub start_line: usize,
    pub end_line: usize,
    pub norm_hash: String,
    pub section_role: SectionRole,
    pub symbols: Vec<String>,
    pub literals: Vec<String>,
    pub paths: Vec<String>,
    pub explicit_links: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MdAnchors {
    pub paths: Vec<String>,
    pub symbols: Vec<String>,
    pub literals: Vec<String>,
    pub explicit_links: Vec<String>,
    pub is_ignored: bool,
}

use std::collections::{HashMap, HashSet};

/// O(1) pre-indexed lookup table, built once per scan.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PathIndex {
    pub scanned_set: HashSet<String>,
    pub excluded_files_set: HashSet<String>,
    pub excluded_dirs: Vec<String>,
    pub lower_map: HashMap<String, String>,
    pub basename_map: HashMap<String, Vec<String>>,
    pub scanned_sorted: Vec<String>,
}

/// Fail-closed classification result for a single raw reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathClass {
    Resolved(String),
    Excluded,
    Placeholder,
    CaseMismatch,
    Ambiguous,
    Shorthand,
    Missing,
}

/// Closed 5-bucket seam emitted to `linker_rust`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RefBuckets {
    pub resolved: Vec<String>,
    pub excluded: Vec<String>,
    pub placeholder: Vec<String>,
    pub unresolved: Vec<String>,
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkDiagnostics {
    pub link: LinkRecord,
    pub excluded_refs: Vec<String>,
    pub placeholder_refs: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LinkerOutput {
    pub links: Vec<LinkRecord>,
    pub present_targets: Vec<String>,
    pub uncovered_targets: Vec<String>,
    pub excluded_refs: Vec<String>,
    pub placeholder_refs: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuideCandidate {
    pub fqn: String,
    pub uri: String,
    pub line: usize,
    pub score: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuideItem {
    pub spec_id: String,
    pub spec_uri: String,
    pub start_line: usize,
    pub signals: Vec<String>,
    pub preview: String,
    pub candidates: Vec<GuideCandidate>,
}

pub fn strip_urls(text: &str) -> String {
    let tokens: Vec<&str> = text
        .split_whitespace()
        .filter(|token| !token.starts_with("http://") && !token.starts_with("https://"))
        .collect();
    tokens.join(" ")
}

pub fn has_normative_signal(text: &str) -> bool {
    let s = strip_urls(text);
    let zh = ["必須", "禁止", "不可", "不得", "一律", "超過", "上限", "下限", "預設"];
    for k in zh.iter() {
        if s.contains(k) {
            return true;
        }
    }
    let lower = s.to_lowercase();
    let en = [
        "must not",
        "forbidden",
        "must",
        "shall",
        "never",
        "always",
        "required",
        "default",
        "limit",
        "timeout",
        "at most",
        "at least",
        "up to",
    ];
    for k in en.iter() {
        if lower.contains(k) {
            return true;
        }
    }
    false
}

pub fn has_numeric_limit(text: &str) -> bool {
    let s = strip_urls(text);
    let cn_units = ["分鐘", "小時", "行", "次", "秒", "天", "處", "個", "%"];
    let en_units = [
        "seconds", "minutes", "hours", "retries", "bytes", "sec", "min", "days", "mib", "kb",
        "gb", "ms", "mb",
    ];
    let mut idx = 0;
    while idx < s.len() {
        let rest = &s[idx..];
        let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits == 0 {
            idx += rest.chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            continue;
        }
        let after = &rest[digits..];
        let trimmed = after.trim_start_matches(' ');
        if cn_units.iter().any(|u| trimmed.starts_with(u)) {
            return true;
        }
        let lower = trimmed.to_lowercase();
        if en_units.iter().any(|u| {
            lower.starts_with(u)
                && lower
                    .as_bytes()
                    .get(u.len())
                    .map_or(true, |b| !b.is_ascii_alphabetic())
        }) {
            return true;
        }
        idx += digits;
    }
    false
}

pub fn classify_guide_signals(text: &str, include_all: bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if has_normative_signal(text) {
        out.push("normative_rule".to_string());
    }
    if has_numeric_limit(text) {
        out.push("numeric_limit".to_string());
    }
    if out.is_empty() && include_all {
        out.push("unlinked".to_string());
    }
    out
}

pub fn flush_ascii_word(buf: &mut String, out: &mut Vec<String>) {
    let stop = ["the", "and", "for", "with", "this", "that", "from", "not", "file", "path", "text", "data", "true", "false", "none", "return", "readme", "docs", "guide"];
    let mut norm = String::new();
    let mut prev_lower = false;
    for ch in buf.chars() {
        if ch.is_ascii_uppercase() && prev_lower {
            norm.push('_');
        }
        norm.push(ch.to_ascii_lowercase());
        prev_lower = ch.is_ascii_lowercase();
    }
    for w in norm.split('_') {
        if w.len() >= 3 && !stop.contains(&w) {
            out.push(w.to_string());
        }
    }
    buf.clear();
}

pub fn flush_cjk_bigrams(cjk: &mut Vec<char>, out: &mut Vec<String>) {
    if cjk.len() >= 2 {
        for w in cjk.windows(2) {
            out.push(format!("{}{}", w[0], w[1]));
        }
    }
    cjk.clear();
}

pub fn tokenize_text(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut buf = String::new();
    let mut cjk: Vec<char> = Vec::new();
    for ch in text.chars() {
        let is_cjk = ('\u{4e00}'..='\u{9fff}').contains(&ch);
        if is_cjk {
            flush_ascii_word(&mut buf, &mut out);
            cjk.push(ch);
        } else if ch.is_ascii_alphanumeric() || ch == '_' {
            flush_cjk_bigrams(&mut cjk, &mut out);
            buf.push(ch);
        } else {
            flush_ascii_word(&mut buf, &mut out);
            flush_cjk_bigrams(&mut cjk, &mut out);
        }
    }
    flush_ascii_word(&mut buf, &mut out);
    flush_cjk_bigrams(&mut cjk, &mut out);
    sorted_unique(&out)
}

pub fn prefix_stems(tokens: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in tokens {
        if t.len() >= 4 && t.is_ascii() {
            out.push(t[..4].to_string());
        }
    }
    sorted_unique(&out)
}

pub fn overlap_count(a: &[String], b: &[String]) -> usize {
    let set: HashSet<&str> = a.iter().map(|s| s.as_str()).collect();
    b.iter().filter(|s| set.contains(s.as_str())).count()
}

pub fn score_code_part(spec_tokens: &[String], ctx_tokens: &[String], ctx_prefixes: &[String], spec_literals: &[String], part: &Part) -> usize {
    let code_tokens = tokenize_text(&format!("{} {} {}", part.id, part.uri, part.symbols.join(" ")));
    let code_prefixes = prefix_stems(&code_tokens);
    let filtered: Vec<String> = spec_literals.iter().filter(|l| *l != "0" && *l != "1" && *l != "2").cloned().collect();
    4 * overlap_count(spec_tokens, &code_tokens)
        + 5 * overlap_count(ctx_tokens, &code_tokens)
        + 3 * overlap_count(ctx_prefixes, &code_prefixes)
        + 2 * overlap_count(&filtered, &part.literals)
}

pub fn rank_candidates(spec_part: &Part, spec_text: &str, code_parts: &[Part], top_k: usize) -> Vec<GuideCandidate> {
    let spec_tokens = tokenize_text(spec_text);
    let ctx_tokens = tokenize_text(&format!("{} {}", spec_part.id, spec_part.uri));
    let ctx_prefixes = prefix_stems(&ctx_tokens);
    let mut scored: Vec<GuideCandidate> = Vec::new();
    for part in code_parts {
        let score = score_code_part(&spec_tokens, &ctx_tokens, &ctx_prefixes, &spec_part.literals, part);
        if score > 0 {
            scored.push(GuideCandidate {
                fqn: part.id.clone(),
                uri: part.uri.clone(),
                line: part.start_line,
                score,
            });
        }
    }
    if scored.is_empty() {
        return scored;
    }
    scored.sort_by(|a, b| b.score.cmp(&a.score).then(a.fqn.cmp(&b.fqn)));
    let top_score = scored[0].score;
    let top_tied = scored.iter().take_while(|c| c.score == top_score).count();
    if top_tied > 3 {
        return Vec::new();
    }
    scored.truncate(top_k.max(1));
    scored
}

pub fn make_preview(text: &str) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() > 160 {
        let mut s: String = collapsed.chars().take(160).collect();
        s.push_str("...");
        s
    } else {
        collapsed
    }
}

pub fn build_guide_items(spec_parts: &[Part], links: &[LinkRecord], code_parts: &[Part], spec_texts: &HashMap<String, String>, include_all: bool, top_k: usize) -> Vec<GuideItem> {
    let unlinked: HashSet<&str> = links.iter().filter(|l| l.status == "unlinked").map(|l| l.spec_id.as_str()).collect();
    let mut out: Vec<GuideItem> = Vec::new();
    for spec in spec_parts {
        if !unlinked.contains(spec.id.as_str()) {
            continue;
        }
        let text = spec_texts.get(&spec.id).map(|s| s.as_str()).unwrap_or("");
        let signals = classify_guide_signals(text, include_all);
        if signals.is_empty() {
            continue;
        }
        let candidates = rank_candidates(spec, text, code_parts, top_k);
        out.push(GuideItem {
            spec_id: spec.id.clone(),
            spec_uri: spec.uri.clone(),
            start_line: spec.start_line,
            signals,
            preview: make_preview(text),
            candidates,
        });
    }
    out
}

pub fn render_fix_guide(repo_name: &str, items: &[GuideItem], max_items: usize) -> String {
    let mut out = format!("# Fix Guide: {}\n\n", repo_name);
    if items.is_empty() {
        out.push_str("No unlinked high-value rules found.\n");
        return out;
    }
    let limit = if max_items == 0 { items.len() } else { max_items.min(items.len()) };
    out.push_str(&format!("Found {} unlinked high-value rule(s).\n\n", items.len()));
    for (i, item) in items.iter().take(limit).enumerate() {
        out.push_str(&format!(
            "{}. `{}` — `{}:L{}` [{}]\n   > {}\n",
            i + 1,
            item.spec_id,
            item.spec_uri,
            item.start_line,
            item.signals.join(", "),
            item.preview
        ));
        if item.candidates.is_empty() {
            out.push_str("   *(none — likely policy/doc-only -> consider `<!-- @ignore -->`)*\n\n");
        } else {
            for c in &item.candidates {
                out.push_str(&format!(
                    "   - `{}` — `{}:L{}` (score {})\n",
                    c.fqn, c.uri, c.line, c.score
                ));
            }
            out.push('\n');
        }
    }
    if items.len() > limit {
        out.push_str(&format!("... and {} more items.\n", items.len() - limit));
    }
    out
}
