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

pub fn norm_hash(text: &str) -> String {
    let s = text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let normalized = s
        .split('\n')
        .map(|l| l.trim_end_matches([' ', '\t']))
        .collect::<Vec<_>>()
        .join("\n");
    let normalized = normalized.trim_matches('\n');
    let digest = <sha2::Sha256 as sha2::Digest>::digest(normalized.as_bytes());
    let hex: String = digest.iter().map(|b| format!("{:02x}", b)).collect();
    hex.chars().take(12).collect()
}

pub fn disambiguate_fqns(raw_fqns: &[String]) -> Vec<String> {
    let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut result: Vec<String> = Vec::new();
    for fqn in raw_fqns {
        let count = counts.get(fqn).copied().unwrap_or(0) + 1;
        counts.insert(fqn.clone(), count);
        if count == 1 {
            result.push(fqn.clone());
        } else {
            result.push(format!("{}#{}", fqn, count));
        }
    }
    result
}

pub fn classify_heading_role(heading: &str) -> SectionRole {
    let h = heading.to_lowercase();
    if ["changelog", "release notes", "history", "migration log", "snapshot"]
        .iter()
        .any(|k| h.contains(k))
    {
        return SectionRole::Snapshot;
    }
    if [
        "reference",
        "appendix",
        "glossary",
        "credits",
        "acknowledgements",
        "license",
    ]
    .iter()
    .any(|k| h.contains(k))
    {
        return SectionRole::Reference;
    }
    SectionRole::Active
}

pub fn classify_backtick_token(tok: &str) -> Option<&'static str> {
    let Some(first) = tok.chars().next() else { return None };
    let exts = [".py", ".rs", ".md", ".toml", ".json", ".ts", ".js", ".go"];
    let low = tok.to_ascii_lowercase();
    let bad_path = [
        tok.chars().any(char::is_whitespace),
        tok.chars().any(|c| "\"'()".contains(c)),
        ["http://", "https://", "mailto:"].iter().any(|s| low.starts_with(s)),
        tok.bytes().all(|b| b == b'/'),
    ]
    .into_iter()
    .any(|x| x);
    let is_path = tok.contains('/') || exts.iter().any(|e| tok.ends_with(e));
    if !bad_path && is_path {
        return Some("path");
    }
    if tok.starts_with("--") {
        return Some("literal");
    }
    let up = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_";
    let ok_lit = [tok.chars().all(|c| up.contains(c)), tok.chars().any(|c| c.is_ascii_uppercase())];
    if ok_lit.into_iter().all(|x| x) {
        return Some("literal");
    }
    let id1 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_";
    let id2 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_.:";
    let ok_sym = [
        id1.contains(first),
        tok.chars().all(|c| id2.contains(c)),
        tok.chars().any(|c| c.is_ascii_alphanumeric()),
    ];
    if ok_sym.into_iter().all(|x| x) {
        return Some("symbol");
    }
    None
}

pub fn strip_fenced_blocks(text: &str) -> Vec<String> {
    let (mut out, mut fence) = (Vec::new(), None::<(u8, usize)>);
    for line in text.lines() {
        let t = line.trim_start();
        let ch = t.as_bytes().first().copied().unwrap_or(0);
        let flen = if [b'`', b'~'].contains(&ch) {
            t.bytes().take_while(|&b| b == ch).count()
        } else {
            0
        };
        if flen >= 3 {
            let closes = fence.map_or(false, |(oc, ol)| {
                [ch == oc, flen >= ol, t[flen..].trim().is_empty()].into_iter().all(|x| x)
            });
            fence = if closes { None } else { fence.or(Some((ch, flen))) };
            continue;
        }
        if fence.is_none() {
            out.push(line.to_string());
        }
    }
    out
}

pub fn extract_inline_links(line: &str, ref_defs: &[(String, String)]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let skip = ["http://", "https://", "mailto:", "#"];
    let parts: Vec<&str> = line.split(']').collect();

    for w in parts.windows(2) {
        if !w[0].contains('[') {
            continue;
        }
        let target = if let Some(r) = w[1].strip_prefix('(') {
            r.split_once(')').map(|(u, _)| u.trim().to_string())
        } else if let Some(id) = w[1].strip_prefix('[') {
            ref_defs
                .iter()
                .find(|(k, _)| k == id.trim())
                .map(|(_, u)| u.clone())
        } else {
            None
        };
        let Some(raw) = target else {
            continue;
        };
        if raw.is_empty() || skip.iter().any(|p| raw.starts_with(p)) {
            continue;
        }
        let stripped = raw.split('#').next().unwrap_or("");
        if !stripped.is_empty() {
            out.push(stripped.to_string());
        }
    }

    out
}

pub fn extract_backtick_spans(line: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut paths: Vec<String> = Vec::new();
    let mut symbols: Vec<String> = Vec::new();
    let mut literals: Vec<String> = Vec::new();
    let pairs = line.matches('`').count() / 2;
    for raw in line.split('`').skip(1).step_by(2).take(pairs) {
        let tok = raw.trim();
        match classify_backtick_token(tok) {
            Some("path") => paths.push(tok.to_string()),
            Some("symbol") => symbols.push(tok.to_string()),
            Some("literal") => literals.push(tok.to_string()),
            _ => {}
        }
    }
    (paths, symbols, literals)
}

pub fn extract_md_anchors(body: &str, ref_defs: &[(String, String)]) -> MdAnchors {
    let lines = strip_fenced_blocks(body);
    let mut paths: Vec<String> = Vec::new();
    let mut symbols: Vec<String> = Vec::new();
    let mut literals: Vec<String> = Vec::new();
    let mut explicit_links: Vec<String> = Vec::new();
    let mut is_ignored = false;

    for line in &lines {
        if line.contains("<!-- @ignore -->") {
            is_ignored = true;
        }
        if let Some(t) = line
            .split_once("<!-- @link:")
            .and_then(|(_, r)| r.split_once("-->"))
        {
            explicit_links.push(t.0.trim().to_string());
        }
        paths.extend(extract_inline_links(line, ref_defs));
        let (p, s, l) = extract_backtick_spans(line);
        paths.extend(p);
        symbols.extend(s);
        literals.extend(l);
    }

    let paths = sorted_unique(&paths);
    let symbols = sorted_unique(&symbols);
    let literals = sorted_unique(&literals);
    let explicit_links = sorted_unique(&explicit_links);

    MdAnchors {
        paths,
        symbols,
        literals,
        explicit_links,
        is_ignored,
    }
}

pub fn parse_heading(line: &str) -> Option<(usize, String)> {
    let trimmed = line.trim_start();
    let mut n = 0usize;
    for c in trimmed.chars() {
        if c == '#' {
            n += 1;
        } else {
            break;
        }
    }
    if n == 0 || n > 4 {
        return None;
    }
    let mut chars = trimmed.chars();
    for _ in 0..n {
        chars.next();
    }
    if chars.next() != Some(' ') {
        return None;
    }
    let text = chars.as_str().trim().to_string();
    Some((n, text))
}

pub fn collect_ref_defs(lines: &[String]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in lines {
        let Some(rest) = line.trim_start().strip_prefix('[') else { continue };
        let Some((id, url)) = rest.split_once("]:") else { continue };
        let (id, url) = (id.trim(), url.trim());
        if !id.is_empty() && !url.is_empty() {
            out.push((id.to_string(), url.to_string()));
        }
    }
    out
}

pub fn parse_markdown(uri: &str, text: &str) -> Vec<Part> {
    let lines: Vec<String> = text.strip_prefix('\u{feff}').unwrap_or(text).lines().map(String::from).collect();
    let (refs, mut fence, mut stk) = (collect_ref_defs(&lines), None::<(u8, usize)>, Vec::<(usize, String, SectionRole)>::new());
    let mut raw = vec![(format!("{uri}::_root"), 1, 0, SectionRole::Active, Vec::<String>::new())];
    for (idx, line) in lines.iter().enumerate() {
        let (ln, t) = (idx + 1, line.trim_start());
        let ch = t.as_bytes().first().copied().unwrap_or(0);
        let flen = if [b'`', b'~'].contains(&ch) { t.bytes().take_while(|&b| b == ch).count() } else { 0 };
        if flen >= 3 {
            let closes = fence.map_or(false, |(oc, ol)| [ch == oc, flen >= ol, t[flen..].trim().is_empty()].into_iter().all(|x| x));
            fence = if closes { None } else { fence.or(Some((ch, flen))) };
            let c = raw.last_mut().unwrap();
            (c.2, _) = (ln, c.4.push(line.clone()));
            continue;
        }
        if let Some((lvl, title)) = fence.is_none().then(|| parse_heading(line)).flatten() {
            stk.retain(|x| x.0 < lvl);
            let r = stk.last().map_or(SectionRole::Active, |x| x.2);
            let role = if r != SectionRole::Active { r } else { classify_heading_role(&title) };
            stk.push((lvl, title, role));
            let bc = stk.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join(" > ");
            raw.push((format!("{uri}::{bc}"), ln, ln, role, vec![line.clone()]));
        } else {
            let c = raw.last_mut().unwrap();
            (c.2, _) = (ln, c.4.push(line.clone()));
        }
    }
    raw.retain(|x| !x.4.is_empty());
    let ids = disambiguate_fqns(&raw.iter().map(|x| x.0.clone()).collect::<Vec<_>>());
    raw.into_iter().zip(ids).map(|((_, s, e, r, b), id)| {
        let (body, mut p) = (b.join("\n"), Part::default());
        let a = extract_md_anchors(&body, &refs);
        (p.id, p.uri, p.start_line, p.end_line) = (id, uri.into(), s, e);
        p.norm_hash = norm_hash(&body);
        p.section_role = if a.is_ignored { SectionRole::Ignored } else { r };
        (p.symbols, p.literals, p.paths, p.explicit_links) = (a.symbols, a.literals, a.paths, a.explicit_links);
        p
    }).collect()
}

pub fn parse_toml_file(uri: &str, text: &str, side: PartSide) -> Vec<Part> {
    let mut secs: Vec<(String, usize, usize, Vec<String>, Vec<String>)> = vec![("_root".into(), 0, 0, vec![], vec![])];
    for (idx, line) in text.strip_prefix('\u{feff}').unwrap_or(text).lines().enumerate() {
        let (ln, t) = (idx + 1, line.trim());
        if t.is_empty() || t.starts_with('#') { continue; }
        if let Some(sec) = t.strip_prefix('[').and_then(|x| x.strip_suffix(']').filter(|x| !x.starts_with('['))) {
            secs.push((sec.trim().into(), ln, ln, vec![line.into()], vec![])); continue;
        }
        let c = secs.last_mut().unwrap();
        c.1 = if c.1 == 0 { ln } else { c.1 };
        c.2 = ln;
        c.3.push(line.into());
        if let Some((k, _)) = line.split_once('=') { c.4.push(k.trim().into()); }
    }
    secs.retain(|s| !s.3.is_empty());
    let ids = disambiguate_fqns(&secs.iter().map(|s| format!("{}::{}", uri, s.0)).collect::<Vec<_>>());
    secs.into_iter().zip(ids).map(|((_, s, e, b, k), id)| {
        let ks = sorted_unique(&k);
        Part { id, uri: uri.into(), side, start_line: s, end_line: e, norm_hash: norm_hash(&b.join("\n")), symbols: ks.clone(), literals: ks, ..Default::default() }
    }).collect()
}

pub fn py_item_header(trimmed: &str, indent: usize) -> Option<(&'static str, String)> {
    let id_ok = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_";
    let hit = [("class ", "class"), ("async def ", "def"), ("def ", "def")]
        .iter()
        .find_map(|(pre, kind)| {
            trimmed
                .strip_prefix(pre)
                .map(|r| r.chars().take_while(|c| id_ok.contains(*c)).collect::<String>())
                .filter(|n| !n.is_empty())
                .map(|n| (*kind, n))
        });
    if hit.is_some() {
        return hit;
    }
    if indent == 0 && !trimmed.contains("==") {
        return trimmed
            .split_once('=')
            .map(|(l, _)| l.trim())
            .filter(|k| {
                !k.is_empty()
                    && k.chars().all(|c| "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_".contains(c))
                    && k.chars().any(|c| c.is_ascii_uppercase())
            })
            .map(|k| ("const", k.to_string()));
    }
    None
}

pub fn parse_python(uri: &str, text: &str) -> Vec<Part> {
    let lines: Vec<&str> = text.strip_prefix('\u{feff}').unwrap_or(text).lines().collect();
    let (mut open, mut parts): (Vec<(usize, usize, bool, String)>, Vec<Part>) = (vec![], vec![]);
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        if t.is_empty() || t.starts_with('#') { continue; }
        let ind = line.len() - t.len();
        open.retain(|o| o.0 < ind);
        for o in &open { parts[o.1].end_line = i + 1; }
        let Some((kind, name)) = py_item_header(t, ind) else { continue; };
        let qual = open.iter().rev().find(|o| o.2 && kind == "def").map_or(name.clone(), |o| format!("{}.{}", o.3, name));
        let idx = parts.len();
        parts.push(Part { id: format!("{uri}::{qual}"), uri: uri.into(), side: PartSide::Code, start_line: i + 1, end_line: i + 1, symbols: sorted_unique(&[name.clone(), qual]), ..Default::default() });
        if kind != "const" { open.push((ind, idx, kind == "class", name)); }
    }
    let ids = disambiguate_fqns(&parts.iter().map(|p| p.id.clone()).collect::<Vec<_>>());
    for (p, id) in parts.iter_mut().zip(ids) { p.id = id; p.norm_hash = norm_hash(&lines[p.start_line - 1..p.end_line].join("\n")); }
    parts
}

pub fn rs_item_header(trimmed: &str) -> Option<(&'static str, String)> {
    let mut s = trimmed;
    for p in ["pub(crate) ", "pub(super) ", "pub ", "async ", "unsafe "] {
        s = s.strip_prefix(p).unwrap_or(s);
    }
    s = s.strip_prefix("const fn ").map_or(s, |_| &s[6..]);
    let id_ok = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_";
    [("fn ", "fn"), ("struct ", "struct"), ("enum ", "enum"), ("trait ", "trait"), ("impl ", "impl"), ("const ", "const"), ("static ", "static"), ("mod ", "mod")]
        .iter()
        .find_map(|&(prefix, kind)| {
            let r = s.strip_prefix(prefix)?;
            let r = if kind == "impl" {
                let r = r.split_once(" for ").map_or(r, |(_, rhs)| rhs);
                r.strip_prefix('<').and_then(|x| x.split_once('>')).map_or(r, |(_, y)| y).trim_start()
            } else {
                r
            };
            let n: String = r.chars().take_while(|c| id_ok.contains(*c)).collect();
            if n.is_empty() { None } else { Some((kind, n)) }
        })
}

pub fn parse_rust(uri: &str, text: &str) -> Vec<Part> {
    let lines: Vec<&str> = text.strip_prefix('\u{feff}').unwrap_or(text).lines().collect();
    let (mut depth, mut lex, mut impl_ctx, mut raw) = (0usize, (0, None, false), None::<(usize, String)>, Vec::new());
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        let hdr = ((lex == (0, None, false)) & !t.starts_with("//")).then(|| rs_item_header(t)).flatten();
        if let Some(("impl", name)) = hdr {
            impl_ctx = Some((depth, name));
        } else if let Some((kind, name)) = hdr {
            let (mut bal, mut seen, mut jl) = (0i32, false, lex);
            let end = lines.iter().enumerate().skip(i).find_map(|(j, ln)| {
                let ((o, c), nl) = rust_line_braces(ln, jl);
                (jl, bal, seen) = (nl, bal + o as i32 - c as i32, seen | (o > 0));
                ((seen & (bal <= 0)) | (!seen & (jl == (0, None, false)) & ln.contains(';'))).then_some(j + 1)
            }).unwrap_or(lines.len());
            let qual = (kind == "fn")
                .then(|| impl_ctx.as_ref().map(|(_, ty)| format!("{ty}::{name}")))
                .flatten()
                .unwrap_or_else(|| name.clone());
            raw.push((format!("{uri}::{qual}"), i + 1, end, norm_hash(&lines[i..end].join("\n")), sorted_unique(&[name, qual])));
        }
        let ((o, c), nl) = rust_line_braces(line, lex);
        (lex, depth) = (nl, depth.saturating_add(o).saturating_sub(c));
        impl_ctx = impl_ctx.filter(|(d, _)| depth > *d);
    }
    let ids = disambiguate_fqns(&raw.iter().map(|x| x.0.clone()).collect::<Vec<_>>());
    raw.into_iter().zip(ids).map(|((_, s, e, nh, syms), id)| {
        let mut p = Part::default();
        (p.id, p.uri, p.side, p.start_line, p.end_line) = (id, uri.into(), PartSide::Code, s, e);
        (p.norm_hash, p.symbols) = (nh, syms);
        p
    }).collect()
}

pub fn parse_external_json_parts(uri: &str, side: PartSide, raw_json: &str) -> Result<Vec<Part>, String> {
    let err = || "adapter_error".to_string();
    let val: serde_json::Value = serde_json::from_str(raw_json).map_err(|_| err())?;
    let arr = val["parts"].as_array().or_else(|| val.as_array()).ok_or_else(err)?;
    let svec = |o: &serde_json::Value, k: &str| o[k].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let roles = [("reference", SectionRole::Reference), ("snapshot", SectionRole::Snapshot), ("ignored", SectionRole::Ignored)];
    let mut out: Vec<Part> = Vec::new();
    for o in arr {
        let id: String = o["id"].as_str().filter(|s| !s.is_empty()).ok_or_else(err)?.into();
        let sl = o["start_line"].as_u64().filter(|&n| n >= 1).ok_or_else(err)? as usize;
        let el = o["end_line"].as_u64().filter(|&n| n as usize >= sl).ok_or_else(err)? as usize;
        let nh: String = o["norm_hash"].as_str().filter(|s| is_valid_fingerprint(Some(*s))).ok_or_else(err)?.into();
        let role = roles.iter().find(|(k, _)| Some(*k) == o["section_role"].as_str()).map_or(SectionRole::Active, |(_, r)| *r);
        out.push(Part {
            id,
            uri: uri.to_string(),
            side,
            start_line: sl,
            end_line: el,
            norm_hash: nh,
            section_role: role,
            symbols: svec(o, "symbols"),
            literals: svec(o, "literals"),
            paths: svec(o, "paths"),
            explicit_links: svec(o, "explicit_links"),
        });
    }
    Ok(out)
}

pub fn run_external_reader(command: &str, args: &[String], uri: &str, side: PartSide, text: &str, timeout_ms: u64) -> Result<Vec<Part>, String> {
    use std::{io::{Read, Write}, process::{Command, Stdio}, time::{Duration, Instant}};
    let mut cmd = Command::new(command);
    cmd.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = cmd.spawn().map_err(|_| "adapter_error".to_string())?;
    if let Some(mut sin) = child.stdin.take() {
        let _ = sin.write_all(serde_json::json!({"uri": uri, "text": text}).to_string().as_bytes());
    }
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    let status = loop {
        if let Some(s) = child.try_wait().map_err(|_| "adapter_error".to_string())? {
            break s;
        }
        if Instant::now() >= deadline {
            let _ = child.kill().and_then(|_| child.wait());
            return Err("adapter_timeout".into());
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let mut out = String::new();
    if !status.success() || child.stdout.take().map_or(true, |mut s| s.read_to_string(&mut out).is_err()) {
        return Err("adapter_error".into());
    }
    parse_external_json_parts(uri, side, &out)
}

pub fn record_reader_failure(
    uri: &str,
    err_code: &str,
    scanned_files: &mut Vec<String>,
    spec_files: &mut Vec<String>,
    code_files: &mut Vec<String>,
    unreadable_files: &mut Vec<(String, String)>,
) {
    scanned_files.retain(|x| x != uri);
    spec_files.retain(|x| x != uri);
    code_files.retain(|x| x != uri);
    unreadable_files.push((uri.to_string(), err_code.to_string()));
    unreadable_files.sort_by(|a, b| a.0.cmp(&b.0));
}

pub fn rust_line_braces(line: &str, st: (usize, Option<usize>, bool)) -> ((usize, usize), (usize, Option<usize>, bool)) {
    let (bs, mut i, mut o, mut c, (mut bc, mut raw, mut s)) = (line.as_bytes(), 0, 0, 0, st);
    while i < bs.len() {
        let r = &bs[i..];
        match (bc > 0, raw, s) {
            (true, _, _) => {
                let d = r.starts_with(b"/*") as isize - r.starts_with(b"*/") as isize;
                (bc, i) = ((bc as isize + d) as usize, i + 1 + usize::from(d != 0));
            }
            (_, Some(h), _) => {
                let end = [r[0] == b'"', r.len() > h, r[1..].iter().take(h).all(|&b| b == b'#')].into_iter().all(|x| x);
                (raw, i) = ((!end).then_some(h), i + 1 + usize::from(end) * h);
            }
            (_, _, true) => {
                let esc = r[0] == b'\\';
                (s, i) = ([esc, r[0] != b'"'].into_iter().any(|x| x), i + 1 + usize::from(esc));
            }
            _ => {
                if r.starts_with(b"//") { break; }
                let prev_id = i.checked_sub(1).map_or(false, |k| [bs[k].is_ascii_alphanumeric(), bs[k] == b'_'].into_iter().any(|x| x));
                let off = [(b"br" as &[u8], 2), (b"cr", 2), (b"r", 1)].iter().find_map(|&(p, n)| r.starts_with(p).then_some(n)).unwrap_or(0);
                let rh = (!prev_id & (off > 0)).then(|| r[off..].iter().take_while(|&&b| b == b'#').count()).filter(|&h| r.get(off + h) == Some(&b'"'));
                if r.starts_with(b"/*") {
                    (bc, i) = (1, i + 2);
                } else if let Some(h) = rh {
                    (raw, i) = (Some(h), i + off + h + 1);
                } else {
                    let e = [r[0] == b'\'', r.get(1) == Some(&b'\\'), r.get(3) == Some(&b'\'')].into_iter().all(|x| x);
                    let ch = [r[0] == b'\'', r.get(1) != Some(&b'\''), r.get(2) == Some(&b'\'')].into_iter().all(|x| x);
                    s = r[0] == b'"';
                    (o, c, i) = (o + usize::from(r[0] == b'{'), c + usize::from(r[0] == b'}'), i + 1 + usize::from(e) * 3 + usize::from(!e & ch) * 2);
                }
            }
        }
    }
    ((o, c), (bc, raw, s))
}
