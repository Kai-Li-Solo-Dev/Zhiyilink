# design.md — cli_rust

Thin CLI and `.zhiyilink.json` Store shell. All verdicts route exclusively
through `core_verdict::core_check` (called inside `cmd_check`). All output JSON
goes through `serde_json::to_string_pretty` (serde_json's default map = sorted
keys → byte-deterministic). All upstream peer functions are referenced by
their published names; DO NOT re-implement them.

---

### require_str

- 拿到：`v: &serde_json::Value`, `key: &str`
- 交出：`Result<String, String>`
- 要做的事：single expression; `v.get(key).and_then(|x| x.as_str()).map(|s| s.to_string()).ok_or_else(|| "invalid_baseline_json".to_string())`; exactly this error text.
- 例子：`require_str(&json!({"a":"hi"}), "a")` → `Ok("hi".to_string())`；`require_str(&json!({}), "a")` → `Err("invalid_baseline_json".to_string())`。

---

### require_strings

- 拿到：`v: &serde_json::Value`, `key: &str`
- 交出：`Result<Vec<String>, String>`
- 要做的事：`arr = v.get(key).and_then(|x| x.as_array()).ok_or_else(|| "invalid_baseline_json".to_string())?`; allocate `out: Vec<String>`; loop `for x in arr {` push `x.as_str().ok_or_else(|| "invalid_baseline_json".to_string())?.to_string()` into `out`; return `Ok(out)`.
- 例子：`require_strings(&json!({"k":["a","b"]}), "k")` → `Ok(vec!["a".into(),"b".into()])`；`require_strings(&json!({}), "k")` → `Err("invalid_baseline_json".into())`。

---

### parse_cli_args

- 拿到：`args: &[String]`
- 交出：`Result<CliArgs, String>`
- 要做的事：
  - 保持極簡（paths <= 9, lines <= 30）：`const USAGE: &str = "usage: zhiyilink <scan|check|guide|clear> [repo] [--json] [--all] [--top-k N] [--max-items N]";`
  - `let Some(cmd) = args.first().filter(|c| ["scan", "check", "guide", "clear"].contains(&c.as_str())) else { return Err(USAGE.into()); };`
  - `let (mut out, mut seen, mut it) = (CliArgs { command: cmd.clone(), repo: ".".into(), as_json: false, include_all: false, top_k: 5, max_items: 20 }, false, args[1..].iter());`
  - `let num = |it: &mut std::slice::Iter<String>, e: &str| it.next().and_then(|s| s.parse().ok()).ok_or_else(|| e.to_string());`
  - `while let Some(a) = it.next()` 內用 5 分支 `match a.as_str()`：`"--json"` → `out.as_json = true`、`"--all"` → `out.include_all = true`、`"--top-k"` → `out.top_k = num(&mut it, "invalid_top_k")?`、`"--max-items"` → `out.max_items = num(&mut it, "invalid_max_items")?`、`s` → `if s.starts_with("--") { return Err(format!("unknown flag: {}", s)); } else if seen { return Err(USAGE.into()); } else { out.repo = s.into(); seen = true; }`；最後 `Ok(out)`。
- 例子：
  - `[]` → `Err("usage: zhiyilink <scan|check|guide|clear> [repo] [--json] [--all] [--top-k N] [--max-items N]")`。
  - `["check"]` → `Ok(CliArgs { command: "check".into(), repo: ".".into(), as_json: false, include_all: false, top_k: 5, max_items: 20 })`。
  - `["scan", "/tmp/repo", "--json", "--all", "--top-k", "3", "--max-items", "7"]` → `Ok(CliArgs { command: "scan".into(), repo: "/tmp/repo".into(), as_json: true, include_all: true, top_k: 3, max_items: 7 })`。
  - `["guide", "--top-k", "abc"]` → `Err("invalid_top_k".to_string())`。
  - `["scan", "--bogus"]` → `Err("unknown flag: --bogus".to_string())`。
  - `["scan", "a", "b"]` → `Err(USAGE.to_string())`。
  - `["nope"]` → `Err(USAGE.to_string())`。

---

### snapshot_to_json

- 拿到：`snap: &Snapshot`, `uncovered_targets: &[String]`, `excluded_refs: &[String]`, `placeholder_refs: &[String]`
- 交出：`String`（pretty-printed, 2-space indent, alphabetical object keys since `serde_json` default has no `preserve_order`）
- 要做的事：
  - 保持精簡（`rustfmt` <= 35 行）：`let c = &snap.coverage;`；以單一 `.map` 建 `links: Vec<serde_json::Value>`（內層直接用 `l.targets.iter().map(|t| json!({"target_id": t.target_id, "uri": t.uri, "kind": t.kind, "fingerprint": t.fingerprint})).collect::<Vec<_>>()` 塞入 `json!({"spec_id": l.spec_id, "spec_uri": l.spec_uri, "status": l.status, "rule_id": l.rule_id, "spec_hash": l.spec_hash, "targets": tgts, "missing_refs": l.missing_refs, "unresolved_refs": l.unresolved_refs})`）。
  - 單次建 `let doc = json!({"schema_version": "2.0", "rule_provenance": snap.rule_provenance, "links": links, "present_targets": snap.present_targets, "unreadable_targets": snap.unreadable_targets, "coverage": {"total_walked_files": c.total_walked_files, "scanned_files": c.scanned_files, "ignored_other_files": c.ignored_other_files, "excluded_files": c.excluded_files, "unreadable_files": c.unreadable_files}, "uncovered_targets": uncovered_targets, "excluded_refs": excluded_refs, "placeholder_refs": placeholder_refs});` 並回傳 `serde_json::to_string_pretty(&doc).unwrap_or_default()`。
- 例子：empty `Snapshot { rule_provenance: "".into(), links: vec![], present_targets: vec![], unreadable_targets: vec![], coverage: Coverage { total_walked_files: 0, scanned_files: vec![], ignored_other_files: vec![], excluded_files: vec![], unreadable_files: vec![] } }` with all three extra slices empty → exactly:
  ```
  {
    "coverage": {
      "excluded_files": [],
      "ignored_other_files": [],
      "scanned_files": [],
      "total_walked_files": 0,
      "unreadable_files": []
    },
    "excluded_refs": [],
    "links": [],
    "placeholder_refs": [],
    "present_targets": [],
    "rule_provenance": "",
    "schema_version": "2.0",
    "uncovered_targets": [],
    "unreadable_targets": []
  }
  ```

---

### parse_link_json

- 拿到：`lv: &serde_json::Value`
- 交出：`Result<LinkRecord, String>`
- 要做的事：
  - `let e = || "invalid_baseline_json".to_string(); let opt = |o: &serde_json::Value, k| o.get(k).and_then(|x| x.as_str()).map(String::from);`
  - `let targets = lv.get("targets").and_then(|x| x.as_array()).ok_or_else(e)?.iter().map(|tv| Ok::<_, String>(TargetRecord { target_id: require_str(tv, "target_id")?, uri: require_str(tv, "uri")?, kind: require_str(tv, "kind")?, fingerprint: opt(tv, "fingerprint") })).collect::<Result<Vec<_>, _>>()?;`
  - `Ok(LinkRecord { spec_id: require_str(lv, "spec_id")?, spec_uri: require_str(lv, "spec_uri")?, status: require_str(lv, "status")?, rule_id: opt(lv, "rule_id"), spec_hash: opt(lv, "spec_hash"), targets, missing_refs: require_strings(lv, "missing_refs")?, unresolved_refs: require_strings(lv, "unresolved_refs")? })`
- 例子：空物件 `{}` → `Err("invalid_baseline_json".into())`；合法 link JSON → `Ok(LinkRecord { ... })`。

---

### snapshot_from_json

- 拿到：`raw: &str`
- 交出：`Result<Snapshot, String>`
- 要做的事：
  - `let e = || "invalid_baseline_json".to_string(); let v: serde_json::Value = serde_json::from_str(raw).map_err(|_| e())?;`
  - `if v.get("schema_version").and_then(|x| x.as_str()) != Some("2.0") { return Err(e()); }`
  - `let cv = v.get("coverage").ok_or_else(e)?; let total = cv.get("total_walked_files").and_then(|x| x.as_u64()).ok_or_else(e)? as usize;`
  - `let links = v.get("links").and_then(|x| x.as_array()).ok_or_else(e)?.iter().map(parse_link_json).collect::<Result<Vec<_>, _>>()?;`
  - `let coverage = Coverage { total_walked_files: total, scanned_files: require_strings(cv, "scanned_files")?, ignored_other_files: require_strings(cv, "ignored_other_files")?, excluded_files: require_strings(cv, "excluded_files")?, unreadable_files: require_strings(cv, "unreadable_files")? };`
  - `Ok(Snapshot { rule_provenance: require_str(&v, "rule_provenance")?, links, present_targets: require_strings(&v, "present_targets")?, unreadable_targets: require_strings(&v, "unreadable_targets")?, coverage })`
- 例子：`"not json"` → `Err("invalid_baseline_json".into())`；`"{\"schema_version\":\"1.0\"}"` → `Err("invalid_baseline_json".into())`；a valid v2.0 blob produced by `snapshot_to_json` round-trips to the same `Snapshot` value; empty links array with valid coverage → `Ok(Snapshot { ... })`.

---

### save_snapshot

- 拿到：`repo: &str`, `json_text: &str`
- 交出：`Result<String, String>`
- 要做的事：
  - `let path = std::path::Path::new(repo).join(".zhiyilink.json");`.
  - `std::fs::write(&path, json_text.as_bytes()).map_err(|e| format!("io_error: {}", e))?`.
  - return `Ok(path.to_string_lossy().to_string())`.
- 例子：`save_snapshot("." , "{}")` writes `./.zhiyilink.json` and returns `Ok("./.zhiyilink.json".to_string())`；`save_snapshot("/tmp/repo", "{}")` returns `Ok("/tmp/repo/.zhiyilink.json".to_string())`；unwritable path → `Err("io_error: ...")`(any leading text `"io_error: "`).

---

### load_snapshot

- 拿到：`repo: &str`
- 交出：`Result<Snapshot, String>`
- 要做的事：
  - `let path = std::path::Path::new(repo).join(".zhiyilink.json");`.
  - if `!path.exists()` → `return Err("no_baseline".to_string())`.
  - `let raw = std::fs::read_to_string(&path).map_err(|e| format!("io_error: {}", e))?;`.
  - return `snapshot_from_json(&raw)`.
- 例子：missing file → `Err("no_baseline".into())`；present valid file → `Ok(Snapshot)` matching `snapshot_from_json`；present malformed file → `Err("invalid_baseline_json".into())`.

---

### parse_repo_files

- 拿到：`repo: &str, ledger: &ScopeLedger`
- 交出：`(Vec<Part>, Vec<Part>, HashMap<String, String>, HashMap<String, String>, Vec<String>, Vec<String>)`
- 要做的事：
  - 嚴格 <= 35 行，用單一 `match (is_spec, ext)` 勿分開寫兩層 `if/match`：
  - `let (mut sp, mut cp, mut hashes, mut texts) = (vec![], vec![], HashMap::new(), HashMap::new());`
  - `let (mut scanned, mut unreadable) = (ledger.scanned_files.clone(), ledger.unreadable_files.iter().map(|e| e.uri.clone()).collect::<Vec<_>>());`
  - `for (is_spec, u) in ledger.spec_files.iter().map(|u| (true, u)).chain(ledger.code_files.iter().map(|u| (false, u)))`:
    - `let Ok(t) = std::fs::read_to_string(Path::new(repo).join(u)) else { scanned.retain(|x| x != u); unreadable.push(u.clone()); continue; };`
    - `hashes.insert(u.clone(), norm_hash(&t)); let ext = Path::new(u).extension().and_then(|e| e.to_str()).unwrap_or("");`
    - `let ps = match (is_spec, ext) { (true, "md") => parse_markdown(u, &t), (true, "toml") => parse_toml_file(u, &t, PartSide::Spec), (false, "py") => parse_python(u, &t), (false, "rs") => parse_rust(u, &t), (false, "toml") => parse_toml_file(u, &t, PartSide::Code), _ => vec![] };`
    - 若 `!is_spec` 則 `cp.extend(ps); continue;`；否則 `let ls: Vec<&str> = t.lines().collect(); for p in ps { texts.insert(p.id.clone(), ls[p.start_line.saturating_sub(1).min(ls.len())..p.end_line.min(ls.len())].join("\n")); sp.push(p); }`
  - 回傳 `(sp, cp, hashes, texts, scanned, unreadable)`。
- 例子：空 `ScopeLedger::default()` → 6 個空集合。

---

### collect_repo_snapshot

- 拿到：`repo: &str`
- 交出：`Result<ScanBundle, String>`
- 要做的事：
  - `if !Path::new(repo).is_dir() { return Err("invalid_root".into()); } let (cfg, ledger) = (load_scope_config(repo)?, walk_repo_scope(repo)?);`
  - `let (spec_parts, code_parts, hashes, spec_texts, scanned, unreadable) = parse_repo_files(repo, &ledger);`
  - `let out = link_all(&spec_parts, &code_parts, &hashes, &ledger, &cfg.placeholder_prefixes);`
  - `let excluded = ledger.excluded_files.iter().map(|e| e.uri.clone()).collect();`
  - `let coverage = Coverage { total_walked_files: ledger.total_walked_files, scanned_files: scanned, ignored_other_files: ledger.ignored_other_files, excluded_files: excluded, unreadable_files: unreadable.clone() };`
  - `let snapshot = Snapshot { rule_provenance: ledger.rule_provenance, links: out.links, present_targets: out.present_targets, unreadable_targets: unreadable, coverage };`
  - `Ok(ScanBundle { snapshot, spec_parts, code_parts, spec_texts, uncovered_targets: out.uncovered_targets, excluded_refs: out.excluded_refs, placeholder_refs: out.placeholder_refs })`
- 例子：`collect_repo_snapshot("/nonexistent/zhiyilink_repo_xyz")` → `Err(...)`。

### format_check_text

- 拿到：`repo: &str, out: &CheckOutput`
- 交出：`String`
- 要做的事：
  - `let s = &out.summary;`；`let mut lines = vec![format!("repo: {}", repo), format!("exit_code: {}", out.exit_code), format!("clean={} suspect={} orphan={} lost={} undecided={} added={} unlinked_specs={}", s.clean, s.suspect, s.orphan, s.lost, s.undecided, s.added, s.unlinked_specs)];`
  - 對 `f in &out.findings`：若 `f.kind != VerdictKind::Clean` 則 `lines.push(format!("- {} kind={:?} rule={} reason={}", f.spec_id, f.kind, f.rule_id, f.reason));`。
  - 回傳 `lines.join("\n")`。
- 例子：`format_check_text(".", &CheckOutput { exit_code: 0, ... })` → `"repo: .\nexit_code: 0\nclean=0 suspect=0 orphan=0 lost=0 undecided=0 added=0 unlinked_specs=0"`。

### format_check_json

- 拿到：`repo: &str, out: &CheckOutput`
- 交出：`String`
- 要做的事：
  - `let findings: Vec<serde_json::Value> = out.findings.iter().map(|f| json!({"spec_id": f.spec_id, "kind": format!("{:?}", f.kind), "reason": f.reason, "rule_id": f.rule_id, "detail_targets": f.detail_targets})).collect();`
  - `let s = &out.summary;`；`let doc = json!({"repo": repo, "exit_code": out.exit_code, "counts": {"clean": s.clean, "suspect": s.suspect, "orphan": s.orphan, "lost": s.lost, "undecided": s.undecided, "added": s.added, "unlinked_specs": s.unlinked_specs}, "added": out.added, "findings": findings});`
  - 回傳 `serde_json::to_string_pretty(&doc).unwrap_or_default()`。
- 例子：`format_check_json("r", &out)` → pretty JSON 含 `"repo"`, `"exit_code"`, `"counts"`, `"added"`, `"findings"`。

### cmd_scan

- 拿到：`repo: &str`
- 交出：`CliResult`
- 要做的事：
  - `let b = match collect_repo_snapshot(repo) { Ok(v) => v, Err(e) => return CliResult { exit_code: 2, output: format!("error: {}", e) } };`
  - `let raw = snapshot_to_json(&b.snapshot, &b.uncovered_targets, &b.excluded_refs, &b.placeholder_refs);`
  - `match save_snapshot(repo, &raw)`：`Ok(p)` → `CliResult { exit_code: 0, output: format!("scan written: {}", p) }`，`Err(e)` → `CliResult { exit_code: 2, output: format!("error: {}", e) }`。
- 例子：`cmd_scan("/nonexistent/zhiyilink_repo_xyz")` → `exit_code: 2`。

### cmd_check

- 拿到：`repo: &str, as_json: bool`
- 交出：`CliResult`
- 要做的事：
  - `let baseline = match load_snapshot(repo) { Ok(v) => v, Err(e) => return CliResult { exit_code: 2, output: format!("error: {}", e) } };`
  - `let current = match collect_repo_snapshot(repo) { Ok(v) => v, Err(e) => return CliResult { exit_code: 2, output: format!("error: {}", e) } };`
  - `match core_check(baseline, current.snapshot)`：
    - `Ok(out)` → `let output = if as_json { format_check_json(repo, &out) } else { format_check_text(repo, &out) }; CliResult { exit_code: out.exit_code, output }`
    - `Err(CoreError::OwnOutputLeaked(p))` → `CliResult { exit_code: 2, output: format!("error: own_output_leaked: {}", p.join(", ")) }`
    - `Err(CoreError::RuleProvenanceMismatch)` → `CliResult { exit_code: 2, output: "error: rule_provenance_mismatch".to_string() }`
    - `Err(CoreError::CoverageMismatch)` → `CliResult { exit_code: 2, output: "error: coverage_mismatch".to_string() }`
- 例子：`cmd_check("/nonexistent/zhiyilink_repo_xyz", false)` → `CliResult { exit_code: 2, output: "error: no_baseline" }`。

### cmd_guide

- 拿到：`repo: &str, include_all: bool, top_k: usize, max_items: usize`
- 交出：`CliResult`
- 要做的事：
  - `let b = match collect_repo_snapshot(repo) { Ok(v) => v, Err(e) => return CliResult { exit_code: 2, output: format!("error: {}", e) } };`
  - `let items = build_guide_items(&b.spec_parts, &b.snapshot.links, &b.code_parts, &b.spec_texts, include_all, top_k);`
  - `let name = Path::new(repo).file_name().and_then(|s| s.to_str()).unwrap_or(repo);`
  - 回傳 `CliResult { exit_code: 0, output: render_fix_guide(name, &items, max_items) }`。
- 例子：`cmd_guide("/nonexistent/zhiyilink_repo_xyz", false, 5, 20)` → `exit_code: 2`。

### cmd_clear

- 拿到：`repo: &str`
- 交出：`CliResult`
- 要做的事：
  - `let p = Path::new(repo).join(".zhiyilink.json");`
  - 若 `!p.exists()` 回傳 `CliResult { exit_code: 0, output: "no baseline to clear".to_string() }`。
  - `match std::fs::remove_file(&p)`：`Ok(())` → `CliResult { exit_code: 0, output: format!("cleared: {}", p.display()) }`，`Err(e)` → `CliResult { exit_code: 2, output: format!("error: {}", e) }`。
- 例子：`cmd_clear("/nonexistent/zhiyilink_repo_xyz")` → `CliResult { exit_code: 0, output: "no baseline to clear" }`。

### run_cli

- 拿到：`args: &[String]`
- 交出：`CliResult`
- 要做的事：
  - `let parsed = match parse_cli_args(args) { Ok(v) => v, Err(e) => return CliResult { exit_code: 2, output: e } };`
  - `match parsed.command.as_str()`：`"scan"` → `cmd_scan(&parsed.repo)`，`"check"` → `cmd_check(&parsed.repo, parsed.as_json)`，`"guide"` → `cmd_guide(&parsed.repo, parsed.include_all, parsed.top_k, parsed.max_items)`，`"clear"` → `cmd_clear(&parsed.repo)`，`_` → `CliResult { exit_code: 2, output: "usage: zhiyilink <scan|check|guide|clear> [repo] [--json] [--all] [--top-k N] [--max-items N]".to_string() }`。
- 例子：`run_cli(&["bad".to_string()])` → `exit_code: 2`。

## Requirement Coverage
- 1: parse_cli_args
- 2: require_str, require_strings, parse_link_json, snapshot_to_json, snapshot_from_json, save_snapshot, load_snapshot
- 3: parse_repo_files, collect_repo_snapshot
- 4: format_check_text, format_check_json
- 5: cmd_scan, cmd_check, cmd_guide, cmd_clear, run_cli
