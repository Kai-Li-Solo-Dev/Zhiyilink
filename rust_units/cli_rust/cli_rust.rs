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

use serde_json::json;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CliArgs {
    pub command: String,
    pub repo: String,
    pub as_json: bool,
    pub include_all: bool,
    pub top_k: usize,
    pub max_items: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CliResult {
    pub exit_code: i32,
    pub output: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanBundle {
    pub snapshot: Snapshot,
    pub spec_parts: Vec<Part>,
    pub code_parts: Vec<Part>,
    pub spec_texts: HashMap<String, String>,
    pub uncovered_targets: Vec<String>,
    pub excluded_refs: Vec<String>,
    pub placeholder_refs: Vec<String>,
}

pub fn require_str(v: &serde_json::Value, key: &str) -> Result<String, String> {
    v.get(key).and_then(|x| x.as_str()).map(|s| s.to_string()).ok_or_else(|| "invalid_baseline_json".to_string())
}

pub fn require_strings(v: &serde_json::Value, key: &str) -> Result<Vec<String>, String> {
    let arr = v.get(key).and_then(|x| x.as_array()).ok_or_else(|| "invalid_baseline_json".to_string())?;
    let mut out: Vec<String> = Vec::new();
    for x in arr {
        out.push(x.as_str().ok_or_else(|| "invalid_baseline_json".to_string())?.to_string());
    }
    Ok(out)
}

pub fn parse_cli_args(args: &[String]) -> Result<CliArgs, String> {
    const USAGE: &str = "usage: zhiyilink <scan|check|guide|clear> [repo] [--json] [--all] [--top-k N] [--max-items N]";
    let Some(cmd) = args.first().filter(|c| ["scan", "check", "guide", "clear"].contains(&c.as_str())) else { return Err(USAGE.into()); };
    let (mut out, mut seen, mut it) = (CliArgs { command: cmd.clone(), repo: ".".into(), as_json: false, include_all: false, top_k: 5, max_items: 20 }, false, args[1..].iter());
    let num = |it: &mut std::slice::Iter<String>, e: &str| it.next().and_then(|s| s.parse().ok()).ok_or_else(|| e.to_string());
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" => out.as_json = true,
            "--all" => out.include_all = true,
            "--top-k" => out.top_k = num(&mut it, "invalid_top_k")?,
            "--max-items" => out.max_items = num(&mut it, "invalid_max_items")?,
            s => if s.starts_with("--") { return Err(format!("unknown flag: {}", s)); } else if seen { return Err(USAGE.into()); } else { out.repo = s.into(); seen = true; },
        }
    }
    Ok(out)
}

pub fn snapshot_to_json(snap: &Snapshot, uncovered_targets: &[String], excluded_refs: &[String], placeholder_refs: &[String]) -> String {
    let c = &snap.coverage;
    let links: Vec<serde_json::Value> = snap.links.iter().map(|l| {
        let tgts: Vec<serde_json::Value> = l.targets.iter().map(|t| json!({"target_id": t.target_id, "uri": t.uri, "kind": t.kind, "fingerprint": t.fingerprint})).collect::<Vec<_>>();
        json!({"spec_id": l.spec_id, "spec_uri": l.spec_uri, "status": l.status, "rule_id": l.rule_id, "spec_hash": l.spec_hash, "targets": tgts, "missing_refs": l.missing_refs, "unresolved_refs": l.unresolved_refs})
    }).collect();
    let doc = json!({"schema_version": "2.0", "rule_provenance": snap.rule_provenance, "links": links, "present_targets": snap.present_targets, "unreadable_targets": snap.unreadable_targets, "coverage": {"total_walked_files": c.total_walked_files, "scanned_files": c.scanned_files, "ignored_other_files": c.ignored_other_files, "excluded_files": c.excluded_files, "unreadable_files": c.unreadable_files}, "uncovered_targets": uncovered_targets, "excluded_refs": excluded_refs, "placeholder_refs": placeholder_refs});
    serde_json::to_string_pretty(&doc).unwrap_or_default()
}

pub fn snapshot_from_json(raw: &str) -> Result<Snapshot, String> {
    let e = || "invalid_baseline_json".to_string();
    let v: serde_json::Value = serde_json::from_str(raw).map_err(|_| e())?;
    if v.get("schema_version").and_then(|x| x.as_str()) != Some("2.0") {
        return Err(e());
    }
    let cv = v.get("coverage").ok_or_else(e)?;
    let total = cv
        .get("total_walked_files")
        .and_then(|x| x.as_u64())
        .ok_or_else(e)? as usize;
    let links = v
        .get("links")
        .and_then(|x| x.as_array())
        .ok_or_else(e)?
        .iter()
        .map(parse_link_json)
        .collect::<Result<Vec<_>, _>>()?;
    let coverage = Coverage {
        total_walked_files: total,
        scanned_files: require_strings(cv, "scanned_files")?,
        ignored_other_files: require_strings(cv, "ignored_other_files")?,
        excluded_files: require_strings(cv, "excluded_files")?,
        unreadable_files: require_strings(cv, "unreadable_files")?,
    };
    Ok(Snapshot {
        rule_provenance: require_str(&v, "rule_provenance")?,
        links,
        present_targets: require_strings(&v, "present_targets")?,
        unreadable_targets: require_strings(&v, "unreadable_targets")?,
        coverage,
    })
}

pub fn save_snapshot(repo: &str, json_text: &str) -> Result<String, String> {
    let path = std::path::Path::new(repo).join(".zhiyilink.json");
    std::fs::write(&path, json_text.as_bytes()).map_err(|e| format!("io_error: {}", e))?;
    Ok(path.to_string_lossy().to_string())
}

pub fn load_snapshot(repo: &str) -> Result<Snapshot, String> {
    let path = std::path::Path::new(repo).join(".zhiyilink.json");
    if !path.exists() {
        return Err("no_baseline".to_string());
    }
    let raw = std::fs::read_to_string(&path).map_err(|e| format!("io_error: {}", e))?;
    snapshot_from_json(&raw)
}

pub fn collect_repo_snapshot(repo: &str) -> Result<ScanBundle, String> {
    if !Path::new(repo).is_dir() {
        return Err("invalid_root".into());
    }
    let (cfg, ledger) = (load_scope_config(repo)?, walk_repo_scope(repo)?);
    let (spec_parts, code_parts, hashes, spec_texts, scanned, unreadable) = parse_repo_files(repo, &ledger);
    let out = link_all(&spec_parts, &code_parts, &hashes, &ledger, &cfg.placeholder_prefixes);
    let excluded = ledger.excluded_files.iter().map(|e| e.uri.clone()).collect();
    let coverage = Coverage { total_walked_files: ledger.total_walked_files, scanned_files: scanned, ignored_other_files: ledger.ignored_other_files, excluded_files: excluded, unreadable_files: unreadable.clone() };
    let snapshot = Snapshot { rule_provenance: ledger.rule_provenance, links: out.links, present_targets: out.present_targets, unreadable_targets: unreadable, coverage };
    Ok(ScanBundle { snapshot, spec_parts, code_parts, spec_texts, uncovered_targets: out.uncovered_targets, excluded_refs: out.excluded_refs, placeholder_refs: out.placeholder_refs })
}

pub fn format_check_text(repo: &str, out: &CheckOutput) -> String {
    let s = &out.summary;
    let mut lines = vec![
        format!("repo: {}", repo),
        format!("exit_code: {}", out.exit_code),
        format!(
            "clean={} suspect={} orphan={} lost={} undecided={} added={} unlinked_specs={}",
            s.clean, s.suspect, s.orphan, s.lost, s.undecided, s.added, s.unlinked_specs
        ),
    ];
    for f in &out.findings {
        if f.kind != VerdictKind::Clean {
            lines.push(format!(
                "- {} kind={:?} rule={} reason={}",
                f.spec_id, f.kind, f.rule_id, f.reason
            ));
        }
    }
    lines.join("\n")
}

pub fn format_check_json(repo: &str, out: &CheckOutput) -> String {
    let findings: Vec<serde_json::Value> = out.findings.iter().map(|f| json!({"spec_id": f.spec_id, "kind": format!("{:?}", f.kind), "reason": f.reason, "rule_id": f.rule_id, "detail_targets": f.detail_targets})).collect();
    let s = &out.summary;
    let doc = json!({"repo": repo, "exit_code": out.exit_code, "counts": {"clean": s.clean, "suspect": s.suspect, "orphan": s.orphan, "lost": s.lost, "undecided": s.undecided, "added": s.added, "unlinked_specs": s.unlinked_specs}, "added": out.added, "findings": findings});
    serde_json::to_string_pretty(&doc).unwrap_or_default()
}

pub fn cmd_scan(repo: &str) -> CliResult {
    let b = match collect_repo_snapshot(repo) {
        Ok(v) => v,
        Err(e) => return CliResult { exit_code: 2, output: format!("error: {}", e) },
    };
    let raw = snapshot_to_json(&b.snapshot, &b.uncovered_targets, &b.excluded_refs, &b.placeholder_refs);
    match save_snapshot(repo, &raw) {
        Ok(p) => CliResult { exit_code: 0, output: format!("scan written: {}", p) },
        Err(e) => CliResult { exit_code: 2, output: format!("error: {}", e) },
    }
}

pub fn cmd_check(repo: &str, as_json: bool) -> CliResult {
    let baseline = match load_snapshot(repo) {
        Ok(v) => v,
        Err(e) => return CliResult { exit_code: 2, output: format!("error: {}", e) },
    };
    let current = match collect_repo_snapshot(repo) {
        Ok(v) => v,
        Err(e) => return CliResult { exit_code: 2, output: format!("error: {}", e) },
    };
    match core_check(baseline, current.snapshot) {
        Ok(out) => {
            let output = if as_json {
                format_check_json(repo, &out)
            } else {
                format_check_text(repo, &out)
            };
            CliResult { exit_code: out.exit_code, output }
        }
        Err(CoreError::OwnOutputLeaked(p)) => CliResult {
            exit_code: 2,
            output: format!("error: own_output_leaked: {}", p.join(", ")),
        },
        Err(CoreError::RuleProvenanceMismatch) => CliResult {
            exit_code: 2,
            output: "error: rule_provenance_mismatch".to_string(),
        },
        Err(CoreError::CoverageMismatch) => CliResult {
            exit_code: 2,
            output: "error: coverage_mismatch".to_string(),
        },
    }
}

pub fn cmd_guide(repo: &str, include_all: bool, top_k: usize, max_items: usize) -> CliResult {
    let b = match collect_repo_snapshot(repo) {
        Ok(v) => v,
        Err(e) => return CliResult { exit_code: 2, output: format!("error: {}", e) },
    };
    let items = build_guide_items(&b.spec_parts, &b.snapshot.links, &b.code_parts, &b.spec_texts, include_all, top_k);
    let name = Path::new(repo).file_name().and_then(|s| s.to_str()).unwrap_or(repo);
    CliResult { exit_code: 0, output: render_fix_guide(name, &items, max_items) }
}

pub fn cmd_clear(repo: &str) -> CliResult {
    let p = Path::new(repo).join(".zhiyilink.json");
    if !p.exists() {
        return CliResult { exit_code: 0, output: "no baseline to clear".to_string() };
    }
    match std::fs::remove_file(&p) {
        Ok(()) => CliResult { exit_code: 0, output: format!("cleared: {}", p.display()) },
        Err(e) => CliResult { exit_code: 2, output: format!("error: {}", e) },
    }
}

pub fn run_cli(args: &[String]) -> CliResult {
    let parsed = match parse_cli_args(args) {
        Ok(v) => v,
        Err(e) => return CliResult { exit_code: 2, output: e },
    };
    match parsed.command.as_str() {
        "scan" => cmd_scan(&parsed.repo),
        "check" => cmd_check(&parsed.repo, parsed.as_json),
        "guide" => cmd_guide(&parsed.repo, parsed.include_all, parsed.top_k, parsed.max_items),
        "clear" => cmd_clear(&parsed.repo),
        _ => CliResult { exit_code: 2, output: "usage: zhiyilink <scan|check|guide|clear> [repo] [--json] [--all] [--top-k N] [--max-items N]".to_string() },
    }
}

pub fn parse_link_json(lv: &serde_json::Value) -> Result<LinkRecord, String> {
    let e = || "invalid_baseline_json".to_string();
    let opt = |o: &serde_json::Value, k| o.get(k).and_then(|x| x.as_str()).map(String::from);
    let targets = lv.get("targets").and_then(|x| x.as_array()).ok_or_else(e)?.iter().map(|tv| Ok::<_, String>(TargetRecord { target_id: require_str(tv, "target_id")?, uri: require_str(tv, "uri")?, kind: require_str(tv, "kind")?, fingerprint: opt(tv, "fingerprint") })).collect::<Result<Vec<_>, _>>()?;
    Ok(LinkRecord { spec_id: require_str(lv, "spec_id")?, spec_uri: require_str(lv, "spec_uri")?, status: require_str(lv, "status")?, rule_id: opt(lv, "rule_id"), spec_hash: opt(lv, "spec_hash"), targets, missing_refs: require_strings(lv, "missing_refs")?, unresolved_refs: require_strings(lv, "unresolved_refs")? })
}

pub fn parse_repo_files(repo: &str, ledger: &ScopeLedger) -> (Vec<Part>, Vec<Part>, HashMap<String, String>, HashMap<String, String>, Vec<String>, Vec<String>) {
    let (mut sp, mut cp, mut hashes, mut texts) = (vec![], vec![], HashMap::new(), HashMap::new());
    let (mut scanned, mut unreadable) = (ledger.scanned_files.clone(), ledger.unreadable_files.iter().map(|e| e.uri.clone()).collect::<Vec<_>>());
    for (is_spec, u) in ledger.spec_files.iter().map(|u| (true, u)).chain(ledger.code_files.iter().map(|u| (false, u))) {
        let Ok(t) = std::fs::read_to_string(Path::new(repo).join(u)) else { scanned.retain(|x| x != u); unreadable.push(u.clone()); continue; };
        hashes.insert(u.clone(), norm_hash(&t));
        let ext = Path::new(u).extension().and_then(|e| e.to_str()).unwrap_or("");
        let ps = match (is_spec, ext) {
            (true, "md") => parse_markdown(u, &t),
            (true, "toml") => parse_toml_file(u, &t, PartSide::Spec),
            (false, "py") => parse_python(u, &t),
            (false, "rs") => parse_rust(u, &t),
            (false, "toml") => parse_toml_file(u, &t, PartSide::Code),
            _ => vec![],
        };
        if !is_spec {
            cp.extend(ps);
            continue;
        }
        let ls: Vec<&str> = t.lines().collect();
        for p in ps {
            texts.insert(p.id.clone(), ls[p.start_line.saturating_sub(1).min(ls.len())..p.end_line.min(ls.len())].join("\n"));
            sp.push(p);
        }
    }
    (sp, cp, hashes, texts, scanned, unreadable)
}
