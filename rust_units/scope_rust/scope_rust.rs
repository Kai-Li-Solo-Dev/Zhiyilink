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

pub fn sha256_hex12(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let result = hasher.finalize();
    let hex: String = result.iter().map(|b| format!("{:02x}", b)).collect();
    hex[..12].to_string()
}

pub fn hash_file_sha12(path: &str) -> Result<String, String> {
    std::fs::read(path)
        .map(|b| sha256_hex12(&b))
        .map_err(|_| "io_error".to_string())
}

pub fn compute_rule_provenance(config_hash: &str, module_versions: &[(String, String)], external_adapters: &[AdapterProvenance]) -> String {
    let mut parts: Vec<String> = vec!["scope_defaults=v1".into(), "heading_roles=v1".into(), format!("config={}", config_hash)];
    let mut mods = module_versions.to_vec();
    mods.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, version) in &mods {
        parts.push(format!("mod:{}={}", name, version));
    }
    let mut exts = external_adapters.to_vec();
    exts.sort_by(|a, b| a.name.cmp(&b.name));
    for adapter in &exts {
        parts.push(format!("ext:{}={}@{}", adapter.name, adapter.version, adapter.exec_sha12));
    }
    let joined = parts.join("\n");
    sha256_hex12(joined.as_bytes())
}

pub fn default_scope_config() -> ScopeConfig {
    ScopeConfig {
        spec_globs: vec![
            "*.md".into(),
            "docs/**/*.md".into(),
            "*.toml.example".into(),
        ],
        exclude_dirs: vec![],
        exclude_globs: vec![],
        exclude_files: vec![],
        placeholder_prefixes: vec![],
        max_depth: 8,
        max_file_bytes: 2_097_152,
        extra_code_extensions: vec![],
        config_hash: "default".into(),
    }
}

pub fn toml_string_array(v: Option<&toml::Value>) -> Option<Vec<String>> {
    v.and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
}

pub fn apply_toml_config(cfg: &mut ScopeConfig, scope: &toml::Value) {
    if let Some(v) = toml_string_array(scope.get("spec_globs")) {
        cfg.spec_globs = v;
    }
    if let Some(v) = toml_string_array(scope.get("exclude_dirs")) {
        cfg.exclude_dirs = v;
    }
    if let Some(v) = toml_string_array(scope.get("exclude_globs")) {
        cfg.exclude_globs = v;
    }
    if let Some(v) = toml_string_array(scope.get("exclude_files")) {
        cfg.exclude_files = v;
    }
    if let Some(v) = toml_string_array(scope.get("placeholder_prefixes")) {
        cfg.placeholder_prefixes = v;
    }
    if let Some(v) = toml_string_array(scope.get("extra_code_extensions")) {
        cfg.extra_code_extensions = v;
    }
    if let Some(n) = scope.get("max_depth").and_then(|v| v.as_integer()) {
        cfg.max_depth = n as usize;
    }
    if let Some(n) = scope.get("max_file_bytes").and_then(|v| v.as_integer()) {
        cfg.max_file_bytes = n as u64;
    }
}

pub fn load_scope_config(root_dir: &str) -> Result<ScopeConfig, String> {
    let mut cfg = default_scope_config();
    let path = std::path::Path::new(root_dir).join("zhiyilink.toml");

    if !path.exists() {
        cfg.config_hash = "default".to_string();
        return Ok(cfg);
    }

    let bytes = std::fs::read(&path).map_err(|_| "io_error".to_string())?;
    cfg.config_hash = sha256_hex12(&bytes);
    let text = String::from_utf8(bytes).map_err(|_| "invalid_toml".to_string())?;
    let val: toml::Value = text.parse().map_err(|_| "invalid_toml".to_string())?;

    let tbl = val.as_table().ok_or_else(|| "invalid_toml".to_string())?;
    let scope = match (tbl.get("scope"), tbl.get("zhiyilink"), tbl.len()) {
        (Some(v), None, 1) | (None, Some(v), 1) => v,
        (None, None, _) => &val,
        _ => return Err("invalid_toml".into()),
    };

    let stbl = scope.as_table().ok_or_else(|| "invalid_toml".to_string())?;
    let known = ["spec_globs", "exclude_dirs", "exclude_globs", "exclude_files", "placeholder_prefixes", "max_depth", "max_file_bytes", "extra_code_extensions"];

    for k in stbl.keys() {
        if !known.contains(&k.as_str()) {
            return Err("invalid_toml".into());
        }
    }

    apply_toml_config(&mut cfg, scope);
    Ok(cfg)
}

pub fn glob_match(pat: &[u8], s: &[u8]) -> bool {
    if pat.starts_with(b"**/") {
        let after = &pat[3..];
        if glob_match(after, s) {
            return true;
        }
        return s
            .iter()
            .position(|&c| c == b'/')
            .map_or(false, |i| glob_match(pat, &s[i + 1..]));
    }
    if pat.starts_with(b"**") {
        let after = &pat[2..];
        return (0..=s.len()).any(|i| glob_match(after, &s[i..]));
    }
    match pat.split_first() {
        None => s.is_empty(),
        Some((&b'*', rest)) => {
            let lim = s.iter().position(|&c| c == b'/').unwrap_or(s.len());
            (0..=lim).any(|i| glob_match(rest, &s[i..]))
        }
        Some((&p, rest)) => match s.split_first() {
            Some((&c, sr)) => {
                if (p == b'?' && c != b'/') || p == c {
                    glob_match(rest, sr)
                } else {
                    false
                }
            }
            None => false,
        },
    }
}

pub fn glob_match_star(pat: &[u8], s: &[u8]) -> bool {
    glob_match(pat, s)
}

pub fn match_glob(pattern: &str, path: &str) -> bool {
    if !pattern.contains('/') {
        let target = path.rsplit('/').next().unwrap_or(path);
        glob_match(pattern.as_bytes(), target.as_bytes())
    } else {
        glob_match(pattern.as_bytes(), path.as_bytes())
    }
}

pub fn is_universal_meta_file(basename: &str) -> bool {
    let lower = basename.to_lowercase();
    let prefixes = ["changelog", "contributing", "security"];
    if prefixes.iter().any(|p| lower.starts_with(p)) {
        return true;
    }
    if !lower.contains("license") {
        return false;
    }
    let allowed = ["md", "txt", "rst", "adoc", "mit", "apache", "gpl", "bsd", "isc"];
    match lower.rsplit_once('.').map(|(_, e)| e) {
        None => true,
        Some(e) => {
            allowed.contains(&e)
                || (!e.is_empty() && e.bytes().all(|b| b.is_ascii_digit()))
        }
    }
}

pub fn matches_exclude_rule(rel_path: &str, config: &ScopeConfig) -> Option<String> {
    let basename = rel_path.rsplit('/').next().unwrap_or(rel_path);
    if basename == ".zhiyilink.json" {
        return Some("own_output".into());
    }
    let segments: Vec<&str> = rel_path.split('/').collect();
    let universal_dirs = [
        ".git", "node_modules", "target", "dist",
        "build", "__pycache__", ".venv", ".pytest_cache",
    ];
    if segments.iter().any(|s| universal_dirs.contains(s)) {
        return Some("universal_exclude_dir".into());
    }
    if segments.iter().any(|s| config.exclude_dirs.iter().any(|d| d.as_str() == *s)) {
        return Some("config_exclude_dir".into());
    }
    if is_universal_meta_file(basename) {
        return Some("universal_meta_file".into());
    }
    if config.exclude_files.iter().any(|f| f.as_str() == basename) {
        return Some("config_exclude_file".into());
    }
    if segments.len() > config.max_depth {
        return Some("max_depth".into());
    }
    if config.exclude_globs.iter().any(|g| match_glob(g, rel_path)) {
        return Some("config_exclude_glob".into());
    }
    None
}

pub fn classify_file_kind(rel_path: &str, config: &ScopeConfig) -> FileKind {
    for g in &config.spec_globs {
        if match_glob(g, rel_path) {
            return FileKind::Spec;
        }
    }
    let basename = rel_path.rsplit('/').next().unwrap_or(rel_path);
    let ext = if basename.contains('.') {
        basename.rsplit('.').next().unwrap_or("")
    } else {
        ""
    };
    if ext == "py" || ext == "rs" {
        return FileKind::Code;
    }
    if basename == "pyproject.toml" || basename == "Cargo.toml" {
        return FileKind::Code;
    }
    if config.extra_code_extensions.iter().any(|e| e == ext) {
        return FileKind::Code;
    }
    FileKind::Other
}

pub fn inspect_file_safety(repo_root_canon: &Path, abs_path: &Path, max_file_bytes: u64) -> Result<(), String> {
    let sym_meta = std::fs::symlink_metadata(abs_path).map_err(|_| "io_error".to_string())?;
    if sym_meta.file_type().is_symlink() {
        let canon = std::fs::canonicalize(abs_path).map_err(|_| "broken_symlink".to_string())?;
        if !canon.starts_with(repo_root_canon) {
            return Err("symlink_outside_repo".into());
        }
    }
    let meta = std::fs::metadata(abs_path).map_err(|_| "io_error".to_string())?;
    if meta.len() > max_file_bytes {
        return Err("oversized".into());
    }
    let mut f = std::fs::File::open(abs_path).map_err(|_| "io_error".to_string())?;
    let mut buf = [0u8; 8192];
    use std::io::Read;
    let n = f.read(&mut buf).map_err(|_| "io_error".to_string())?;
    if buf[..n].contains(&0u8) {
        return Err("binary_file".into());
    }
    Ok(())
}

pub fn to_rel_posix(abs: &Path, root: &Path) -> String {
    let rel = abs.strip_prefix(root).unwrap_or(abs);
    rel.components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>().join("/")
}

pub fn is_pruned_dir(rel: &str, config: &ScopeConfig) -> bool {
    let base = rel.rsplit('/').next().unwrap_or(rel);
    [".git", "node_modules", "target", "dist", "build", "__pycache__", ".venv", ".pytest_cache"].contains(&base) || config.exclude_dirs.iter().any(|d| d == base)
}

pub fn classify_walked_file(
    rel: &str,
    abs: &Path,
    config: &ScopeConfig,
    gitignore: &ignore::gitignore::Gitignore,
    root_canon: &Path,
    ledger: &mut ScopeLedger,
) {
    if gitignore
        .matched_path_or_any_parents(Path::new(rel), false)
        .is_ignore()
    {
        ledger.excluded_files.push(FileEntry {
            uri: rel.to_string(),
            reason: "gitignore".into(),
        });
        return;
    }
    if let Some(reason) = matches_exclude_rule(rel, config) {
        ledger.excluded_files.push(FileEntry {
            uri: rel.to_string(),
            reason,
        });
        return;
    }
    match classify_file_kind(rel, config) {
        FileKind::Other => {
            ledger.ignored_other_files.push(rel.to_string());
        }
        kind => match inspect_file_safety(root_canon, abs, config.max_file_bytes) {
            Ok(()) => {
                ledger.scanned_files.push(rel.to_string());
                match kind {
                    FileKind::Spec => ledger.spec_files.push(rel.to_string()),
                    FileKind::Code => ledger.code_files.push(rel.to_string()),
                    FileKind::Other => {}
                }
            }
            Err(e) => {
                ledger.unreadable_files.push(FileEntry {
                    uri: rel.to_string(),
                    reason: e,
                });
            }
        },
    }
}

pub fn finalize_ledger(ledger: &mut ScopeLedger) {
    ledger.scanned_files.sort();
    ledger.spec_files.sort();
    ledger.code_files.sort();
    ledger.ignored_other_files.sort();
    ledger.excluded_dirs.sort();
    ledger.excluded_files.sort_by(|a, b| a.uri.cmp(&b.uri));
    ledger.unreadable_files.sort_by(|a, b| a.uri.cmp(&b.uri));
}

pub fn walk_repo_scope(root_dir: &str) -> Result<ScopeLedger, String> {
    let config = load_scope_config(root_dir)?;
    let root = Path::new(root_dir);
    let root_canon = std::fs::canonicalize(root).map_err(|e| e.to_string())?;
    let mut gb = ignore::gitignore::GitignoreBuilder::new(root);
    if root.join(".gitignore").exists() {
        let _ = gb.add(root.join(".gitignore"));
    }
    let gi = gb.build().map_err(|e| e.to_string())?;
    let mut stack = vec![root.to_path_buf()];
    let mut ledger = ScopeLedger::default();
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for entry in rd.flatten() {
            let p = entry.path();
            let rel = to_rel_posix(&p, root);
            let is_dir = entry.file_type().map_or(false, |t| t.is_dir());
            if is_dir && is_pruned_dir(&rel, &config) {
                ledger.excluded_dirs.push(rel);
            } else if is_dir {
                stack.push(p);
            } else {
                ledger.total_walked_files += 1;
                classify_walked_file(&rel, &p, &config, &gi, &root_canon, &mut ledger);
            }
        }
    }
    ledger.rule_provenance = compute_rule_provenance(&config.config_hash, &[], &[]);
    finalize_ledger(&mut ledger);
    Ok(ledger)
}
