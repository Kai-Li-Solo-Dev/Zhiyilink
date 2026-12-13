# design.md — linker_rust

Deterministic L0 Linker for `zhiyilink` v0.2. Consumes `path_resolver_rust`'s `PathIndex` / `RefBuckets` seam and `core_verdict`'s `TargetRecord` / `LinkRecord` / `sorted_unique`. Pure Rust, zero filesystem I/O. 13 functions total (≤15 cap).

## Shared types (`型別.rs`)

- `LinkDiagnostics { link: LinkRecord, excluded_refs: Vec<String>, placeholder_refs: Vec<String> }` — `#[derive(Debug, Clone, PartialEq, Eq)]` (no `Default`, because `LinkRecord` has no `Default`).
- `LinkerOutput { links: Vec<LinkRecord>, present_targets: Vec<String>, uncovered_targets: Vec<String>, excluded_refs: Vec<String>, placeholder_refs: Vec<String> }` — `#[derive(Debug, Clone, Default, PartialEq, Eq)]`.

Upstream types (`TargetRecord`, `LinkRecord`, `sorted_unique`, `Part`, `SectionRole`, `ScopeLedger`, `PathIndex`, `RefBuckets`, `build_path_index`, `classify_refs`) are already inlined by Zhiyi — never redeclare them, never `use crate::...` for them.

---

### make_symbol_target
- 拿到：`part: &Part`（含 `id`、`uri`、`norm_hash` 等欄位）
- 交出：`TargetRecord`（`target_id`、`uri`、`kind`、`fingerprint`）
- 要做的事：建立 `TargetRecord`；`target_id = part.id.clone()`；`uri = part.uri.clone()`；`kind = "symbol".to_string()`；若 `part.norm_hash.is_empty()` 則 `fingerprint = None`，否則 `fingerprint = Some(part.norm_hash.clone())`；回傳該 struct。
- 例子：`part = Part { id: "src/a.rs::foo", uri: "src/a.rs", norm_hash: "abc123", .. }` → `TargetRecord { target_id: "src/a.rs::foo", uri: "src/a.rs", kind: "symbol", fingerprint: Some("abc123") }`；`norm_hash = ""` → `fingerprint: None`。

### make_file_target
- 拿到：`uri: &str`、`file_hashes: &HashMap<String, String>`
- 交出：`TargetRecord`
- 要做的事：建立 `TargetRecord`；`target_id = uri.to_string()`；`uri = uri.to_string()`；`kind = "file".to_string()`；`fingerprint = file_hashes.get(uri).cloned()`（找不到即 `None`）；回傳。
- 例子：`uri = "src/a.rs"`, `file_hashes = {"src/a.rs": "def456"}` → `TargetRecord { target_id: "src/a.rs", uri: "src/a.rs", kind: "file", fingerprint: Some("def456") }`；`file_hashes = {}` → `fingerprint: None`。

### dedup_targets
- 拿到：`targets: Vec<TargetRecord>`
- 交出：`Vec<TargetRecord>`
- 要做的事：用 `HashSet<String>` 追蹤已見 `target_id`；依序走訪 `targets`，若 `seen.insert(t.target_id.clone())` 回傳 `true` 則 push 到 `out`（保留第一次出現）；最後 `out.sort_by(|a, b| a.target_id.cmp(&b.target_id))`；回傳 `out`。
- 例子：`[t(id="b"), t(id="a"), t(id="b")]` → `[t(id="a"), t(id="b")]`（第一個 "b" 保留）。

### tier_explicit
- 拿到：`spec: &Part`、`code_parts: &[Part]`、`file_hashes: &HashMap<String, String>`、`index: &PathIndex`、`placeholder_prefixes: &[String]`
- 交出：`(Vec<TargetRecord>, RefBuckets)`
- 要做的事：先建 `code_ids: HashSet<&str> = code_parts.iter().map(|p| p.id.as_str()).collect()`；走訪 `spec.explicit_links` 的每個 `link`，若 `code_ids.contains(link.as_str())` 則在 `code_parts` 找 `p.id == *link` 的 Part 並 push `make_symbol_target(p)`，否則 push `link.clone()` 到 `remaining`；呼叫 `classify_refs(&spec.uri, &remaining, index, placeholder_prefixes)` 得 `buckets`；對 `buckets.resolved` 每個 `uri` push `make_file_target(uri, file_hashes)`；回傳 `(dedup_targets(targets), buckets)`。
- 例子：`spec.explicit_links = ["src/a.rs::foo", "src/b.rs"]`，`code_parts` 含 `Part{id:"src/a.rs::foo"}`，`classify_refs` 回 `resolved=["src/b.rs"]` → `targets = [make_symbol_target(part_a), make_file_target("src/b.rs")]`，回傳 `(dedup_targets(targets), buckets)`。

### tier_qualified
- 拿到：`spec: &Part`、`code_parts: &[Part]`
- 交出：`Vec<TargetRecord>`
- 要做的事：走訪 `spec.symbols` 的每個 `sym`；若 `sym` 不含 `.` 也不含 `::` 則跳過；令 `suffix = format!("::{}", sym)`；走訪 `code_parts` 的每個 `p`，若 `p.symbols.iter().any(|s| s == sym)` 或 `p.id.ends_with(&suffix)` 則 push `make_symbol_target(p)`；回傳 `dedup_targets(targets)`。
- 例子：`spec.symbols = ["Foo.bar", "baz"]`，`code_parts = [Part{id:"x::Foo.bar", symbols:["Foo.bar"]}, Part{id:"y::baz", symbols:["baz"]}]` → 只有 "Foo.bar" 含 `.` 且匹配 Part x → `[make_symbol_target(x)]`。

### tier_colocated
- 拿到：`spec: &Part`、`resolved_uris: &[String]`、`code_parts: &[Part]`
- 交出：`Vec<TargetRecord>`
- 要做的事：建 `uri_set: HashSet<&str> = resolved_uris.iter().map(|s| s.as_str()).collect()`；走訪 `spec.symbols` 的每個 `sym`，走訪 `code_parts` 的每個 `p`，若 `uri_set.contains(p.uri.as_str())` 且 `p.symbols.iter().any(|s| s == sym)` 則 push `make_symbol_target(p)`；回傳 `dedup_targets(targets)`。
- 例子：`spec.symbols = ["foo"]`，`resolved_uris = ["src/a.rs"]`，`code_parts = [Part{uri:"src/a.rs", symbols:["foo"]}, Part{uri:"src/b.rs", symbols:["foo"]}]` → 只有第一個匹配 → `[make_symbol_target(first)]`。

### tier_unique
- 拿到：`spec: &Part`、`code_parts: &[Part]`
- 交出：`Vec<TargetRecord>`
- 要做的事：走訪 `spec.symbols` 的每個 `sym`；若 `sym.len() < 4` 則跳過；收集 `matches: Vec<&Part> = code_parts.iter().filter(|p| p.symbols.iter().any(|s| s == sym)).collect()`；若 `matches.len() == 1` 則 push `make_symbol_target(matches[0])`；回傳 `dedup_targets(targets)`。
- 例子：`spec.symbols = ["foobar", "ab"]`，`code_parts = [Part{id:"x", symbols:["foobar"]}, Part{id:"y", symbols:["foobar"]}, Part{id:"z", symbols:["ab"]}]` → "foobar" 出現 2 次跳過，"ab" 長度 < 4 跳過 → `[]`；若 `code_parts = [Part{id:"x", symbols:["foobar"]}]` → `[make_symbol_target(x)]`。

### tier_file_ref
- 拿到：`resolved_uris: &[String]`、`file_hashes: &HashMap<String, String>`
- 交出：`Vec<TargetRecord>`
- 要做的事：對 `resolved_uris` 每個 `uri` 呼叫 `make_file_target(uri, file_hashes)` 收集成 `targets`；回傳 `dedup_targets(targets)`。
- 例子：`resolved_uris = ["src/b.rs", "src/a.rs"]`，`file_hashes = {"src/a.rs": "h1"}` → `[make_file_target("src/a.rs"), make_file_target("src/b.rs")]`（依 target_id 排序）。

### select_tier
- 拿到：`spec: &Part`、`code_parts: &[Part]`、`file_hashes: &HashMap<String, String>`、`resolved_uris: &[String]`、`explicit_targets: Vec<TargetRecord>`
- 交出：`(Vec<TargetRecord>, Option<String>)`
- 要做的事：若 `!explicit_targets.is_empty()` 回傳 `(explicit_targets, Some("linker.v2.explicit".to_string()))`；令 `q = tier_qualified(spec, code_parts)`，若非空回傳 `(q, Some("linker.v2.qualified".to_string()))`；令 `c = tier_colocated(spec, resolved_uris, code_parts)`，若非空回傳 `(c, Some("linker.v2.colocated".to_string()))`；令 `u = tier_unique(spec, code_parts)`，若非空回傳 `(u, Some("linker.v2.unique".to_string()))`；令 `f = tier_file_ref(resolved_uris, file_hashes)`，若非空回傳 `(f, Some("linker.v2.file_ref".to_string()))`；否則回傳 `(Vec::new(), None)`。
- 例子：`explicit_targets = []`，`tier_qualified` 回 `[t]` → `([t], Some("linker.v2.qualified"))`；全部空 → `(Vec::new(), None)`。

### link_one_spec
- 拿到：`spec: &Part`、`code_parts: &[Part]`、`file_hashes: &HashMap<String, String>`、`index: &PathIndex`、`placeholder_prefixes: &[String]`
- 交出：`LinkDiagnostics`
- 要做的事：
  1. 僅建一次 `LinkRecord`（`rustfmt` <= 35 行）：`let spec_hash = (!spec.norm_hash.is_empty()).then(|| spec.norm_hash.clone());`；`let mut link = LinkRecord { spec_id: spec.id.clone(), spec_uri: spec.uri.clone(), status: "non_binding".into(), rule_id: Some("linker.v2.non_binding".into()), spec_hash, targets: vec![], missing_refs: vec![], unresolved_refs: vec![] };`
  2. 若 `spec.section_role != SectionRole::Active`：直接 `return LinkDiagnostics { link, excluded_refs: vec![], placeholder_refs: vec![] };`
  3. 否則就地更新 `link`：`let pb = classify_refs(&spec.uri, &spec.paths, index, placeholder_prefixes); let (et, eb) = tier_explicit(spec, code_parts, file_hashes, index, placeholder_prefixes); (link.targets, link.rule_id) = select_tier(spec, code_parts, file_hashes, &pb.resolved, et); link.status = if link.targets.is_empty() { "unlinked" } else { "linked" }.into(); let m = |a: &[String], b: &[String]| sorted_unique(&[a, b].concat()); link.missing_refs = m(&pb.missing, &eb.missing); link.unresolved_refs = m(&pb.unresolved, &eb.unresolved); LinkDiagnostics { link, excluded_refs: m(&pb.excluded, &eb.excluded), placeholder_refs: m(&pb.placeholder, &eb.placeholder) }`。
- 例子：`spec.section_role = Active`，`spec.explicit_links = ["src/a.rs::foo"]`，`code_parts` 含 `Part{id:"src/a.rs::foo"}` → `status="linked"`, `rule_id=Some("linker.v2.explicit")`；`spec.section_role = Reference` → `status="non_binding"`, `rule_id=Some("linker.v2.non_binding")`；全空 → `status="unlinked"`, `rule_id=None`。

### compute_present_targets
- 拿到：`code_parts: &[Part]`、`file_hashes: &HashMap<String, String>`
- 交出：`Vec<String>`
- 要做的事：令 `all: Vec<String> = code_parts.iter().map(|p| p.id.clone()).collect()`；`all.extend(file_hashes.keys().cloned())`；回傳 `sorted_unique(&all)`。
- 例子：`code_parts = [Part{id:"a"}, Part{id:"b"}]`，`file_hashes = {"c": "h"}` → `["a", "b", "c"]`。

### compute_uncovered_targets
- 拿到：`links: &[LinkRecord]`、`present_targets: &[String]`
- 交出：`Vec<String>`
- 要做的事：建 `covered_ids: HashSet<&str>` 與 `covered_uris: HashSet<&str>`；走訪 `links`，若 `link.status != "linked"` 則跳過；對每個 `t in &link.targets` 插入 `t.target_id.as_str()` 到 `covered_ids`、`t.uri.as_str()` 到 `covered_uris`；走訪 `present_targets` 的每個 `pt`：若 `covered_ids.contains(pt.as_str())` 則跳過；令 `uri_part = pt.split("::").next().unwrap_or(pt.as_str())`；若 `covered_uris.contains(uri_part)` 則跳過；否則 push `pt.clone()` 到 `out`；回傳 `sorted_unique(&out)`。
- 例子：`links = [LinkRecord{status:"linked", targets:[TargetRecord{target_id:"a", uri:"a"}]}]`，`present_targets = ["a", "b", "c::d"]` → `["b", "c::d"]`。

### link_all
- 拿到：`spec_parts: &[Part]`、`code_parts: &[Part]`、`file_hashes: &HashMap<String, String>`、`ledger: &ScopeLedger`、`placeholder_prefixes: &[String]`
- 交出：`LinkerOutput`
- 要做的事：令 `index = build_path_index(ledger)`；建 `links: Vec<LinkRecord>`、`excluded: Vec<String>`、`placeholder: Vec<String>`；走訪 `spec_parts` 的每個 `spec`，呼叫 `link_one_spec(spec, code_parts, file_hashes, &index, placeholder_prefixes)` 得 `diag`，push `diag.link` 到 `links`，`excluded.extend(diag.excluded_refs)`，`placeholder.extend(diag.placeholder_refs)`；令 `present_targets = compute_present_targets(code_parts, file_hashes)`；令 `uncovered_targets = compute_uncovered_targets(&links, &present_targets)`；回傳 `LinkerOutput { links, present_targets, uncovered_targets, excluded_refs: sorted_unique(&excluded), placeholder_refs: sorted_unique(&placeholder) }`。
- 例子：`spec_parts = [Part{id:"s1", section_role:Active, ...}]`，`code_parts = [...]`，`ledger = ScopeLedger::default()` → `LinkerOutput { links: [...], present_targets: [...], uncovered_targets: [...], excluded_refs: [...], placeholder_refs: [...] }`。

---

## Requirement Coverage

- 1: make_symbol_target, make_file_target, dedup_targets
- 2: tier_explicit, tier_qualified, tier_colocated, tier_unique, tier_file_ref
- 3: link_one_spec (uses select_tier, tier_explicit, classify_refs, sorted_unique)
- 4: compute_present_targets, compute_uncovered_targets
- 5: link_all (uses build_path_index, link_one_spec, compute_present_targets, compute_uncovered_targets)
