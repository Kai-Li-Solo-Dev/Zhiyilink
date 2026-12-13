# design.md — path_resolver_rust

## Notes
- `型別.rs` declares ONLY `PathIndex`, `PathClass`, `RefBuckets` (with the exact derives required by spec §3). No `ScopeLedger` / `FileEntry` are redeclared; they are inlined from `scope_rust`.
- Assumption recorded here for Code Builder: `ledger.scanned_files: Vec<FileEntry>`, `ledger.excluded_files: Vec<FileEntry>` (each has `.uri: String`), `ledger.excluded_dirs: Vec<String>`, and `ScopeLedger` derives `Default`.
- `sorted_unique` is imported from `core_verdict`.
- No trivial 1-line enum-constructor wrappers exist; every listed function has real logic and obeys `paths <= 10`, `nesting <= 3`, `lines <= 40`.

---

### normalize_rel_path
- 拿到：raw: &str
- 交出：String
- 要做的事：先 `let replaced = raw.replace('\\', "/")`；宣告 `let mut stack: Vec<&str> = Vec::new()`；對 `replaced.split('/')` 迴圈，`let seg`：若 `seg.is_empty() || seg == "."` 則 `continue`；若 `seg == ".."` 則 `stack.pop()`，若結果為 `None` 立即 `return String::new()`；否則 `stack.push(seg)`；迴圈結束回傳 `stack.join("/")`。
- 例子：
  - normalize_rel_path("") → ""
  - normalize_rel_path("a/b/../c") → "a/c"
  - normalize_rel_path("./a//b/") → "a/b"
  - normalize_rel_path("../x") → ""
  - normalize_rel_path("a\\b\\c") → "a/b/c"
  - normalize_rel_path(".") → ""
  - normalize_rel_path("a/../../b") → ""

### join_spec_relative
- 拿到：spec_uri: &str, raw_ref: &str
- 交出：String
- 要做的事：`let ns = spec_uri.replace('\\', "/")`；`let combined = match ns.rfind('/') { Some(i) => format!("{}/{}", &ns[..i], raw_ref), None => raw_ref.to_string() }`；回傳 `normalize_rel_path(&combined)`。
- 例子：
  - join_spec_relative("docs/spec.md", "foo.rs") → "docs/foo.rs"
  - join_spec_relative("spec.md", "foo.rs") → "foo.rs"
  - join_spec_relative("docs/spec.md", "../a/b.rs") → "a/b.rs"
  - join_spec_relative("a/b/c.md", "./x") → "a/b/x"
  - join_spec_relative("spec.md", "") → ""

### is_placeholder_ref
- 拿到：raw: &str, custom_prefixes: &[String]
- 交出：bool
- 要做的事：`let universal = raw.contains('<') || raw.contains('{') || raw.contains("...") || raw.starts_with("path/to/")`；若 `universal` 為 true 回傳 true；否則 `let norm = normalize_rel_path(raw)`；回傳 `custom_prefixes.iter().any(|p| !p.is_empty() && norm.starts_with(p.as_str()))`。
- 例子：
  - is_placeholder_ref("<file>", &[]) → true
  - is_placeholder_ref("{env}/x", &[]) → true
  - is_placeholder_ref("a/.../b", &[]) → true
  - is_placeholder_ref("path/to/x", &[]) → true
  - is_placeholder_ref("src/lib.rs", &[]) → false
  - is_placeholder_ref("vendor/lib.rs", &["vendor/".to_string()]) → true
  - is_placeholder_ref("src/lib.rs", &["vendor/".to_string()]) → false
  - is_placeholder_ref("src/lib.rs", &[String::new()]) → false

### build_path_index
- 拿到：`ledger: &ScopeLedger`
- 交出：`PathIndex`
- 要做的事：
  1. 宣告 `scanned_set: HashSet<String>`、`scanned_vec: Vec<String>`、`basename_map: HashMap<String, Vec<String>>`、`lower_map: HashMap<String, String>`；對 `ledger.scanned_files.iter()` 迴圈，每個 `raw`：`let p = normalize_rel_path(raw);`；若 `p.is_empty() || scanned_set.contains(&p)` 則 `continue`；`scanned_set.insert(p.clone());`；`scanned_vec.push(p.clone());`；`let base = p.rsplit('/').next().unwrap_or("").to_string();`；`basename_map.entry(base).or_insert_with(Vec::new).push(p.clone());`；`lower_map.entry(p.to_lowercase()).or_insert(p);`。
  2. 用 iterator chain 一次建 `excluded_files_set: HashSet<String>`（避免多餘迴圈與超行）：`let mut excluded_files_set: HashSet<String> = ledger.excluded_files.iter().map(|fe| fe.uri.as_str()).chain(ledger.ignored_other_files.iter().map(|s| s.as_str())).map(normalize_rel_path).filter(|p| !p.is_empty()).collect();`。
  3. 蒐集所有已存在檔案路徑並補齊祖先目錄到 `excluded_files_set`（**不**塞進 `excluded_dirs`）：`let all: Vec<String> = scanned_vec.iter().chain(excluded_files_set.iter()).cloned().collect();`；對 `for p in &all`：`let mut cur: &str = p.as_str(); while let Some(i) = cur.rfind('/') { cur = &cur[..i]; excluded_files_set.insert(cur.to_string()); }`（`cur` 必須為 `&str`）。
  4. `let excluded_dirs: Vec<String> = ledger.excluded_dirs.iter().map(|d| normalize_rel_path(d)).collect();`；`let scanned_sorted = sorted_unique(&scanned_vec);`；回傳 `PathIndex { scanned_set, excluded_files_set, excluded_dirs, lower_map, basename_map, scanned_sorted }`。
- 例子：
  - 空 ledger（各欄位皆空）→ PathIndex::default()
  - ledger.scanned_files = ["src/lib.rs"], excluded_files = [], ignored_other_files = [], excluded_dirs = [] → scanned_set={"src/lib.rs"}, scanned_sorted=["src/lib.rs"], basename_map={"lib.rs": ["src/lib.rs"]}, lower_map={"src/lib.rs": "src/lib.rs"}, excluded_files_set={"src"}（祖先目錄前綴）, excluded_dirs=[]
  - ledger.scanned_files = ["SRC/App.rs"], excluded_files = [FileEntry{uri:"a/b.rs", reason:""}], ignored_other_files = ["zhiyilink.toml"], excluded_dirs = ["vendor"] → scanned_set={"SRC/App.rs"}, excluded_files_set={"a/b.rs", "a", "zhiyilink.toml", "SRC"}（含祖先目錄 "a" 與 "SRC"）, excluded_dirs=["vendor"], lower_map={"src/app.rs": "SRC/App.rs"}, basename_map={"App.rs": ["SRC/App.rs"]}
  - ledger.scanned_files = ["src/util/helpers.rs"], excluded_files = [], ignored_other_files = [], excluded_dirs = [] → excluded_files_set={"src/util", "src"}（兩層祖先目錄前綴，皆在 excluded_files_set 而非 excluded_dirs）

### is_excluded_path
- 拿到：norm: &str, index: &PathIndex
- 交出：bool
- 要做的事：若 `index.excluded_files_set.contains(norm)` 回傳 true；否則回傳 `index.excluded_dirs.iter().any(|d| !d.is_empty() && (norm == d.as_str() || norm.starts_with(format!("{}/", d).as_str())))`。
- 例子（假設 index.excluded_files_set = {"a/b.rs"} 且 excluded_dirs = ["vendor"]）：
  - is_excluded_path("a/b.rs", &idx) → true
  - is_excluded_path("vendor", &idx) → true
  - is_excluded_path("vendor/x/y.rs", &idx) → true
  - is_excluded_path("vendorx/y.rs", &idx) → false
  - is_excluded_path("other", &idx) → false

### resolve_exact
- 拿到：norm: &str, index: &PathIndex
- 交出：Option<PathClass>
- 要做的事：若 `norm.is_empty()` 回傳 `None`；若 `index.scanned_set.contains(norm)` 回傳 `Some(PathClass::Resolved(norm.to_string()))`；若 `is_excluded_path(norm, index)` 回傳 `Some(PathClass::Excluded)`；否則回傳 `None`。
- 例子（假設 index.scanned_set = {"a.rs"} 且 excluded_files_set = {"vendor/x"}）：
  - resolve_exact("a.rs", &idx) → Some(PathClass::Resolved("a.rs".to_string()))
  - resolve_exact("vendor/x", &idx) → Some(PathClass::Excluded)
  - resolve_exact("nope", &idx) → None
  - resolve_exact("", &idx) → None

### match_case_mismatch
- 拿到：rel: &str, root: &str, index: &PathIndex
- 交出：bool
- 要做的事：回傳 `index.lower_map.contains_key(&rel.to_lowercase()) || index.lower_map.contains_key(&root.to_lowercase())`。
- 例子（假設 index.lower_map = {"foo.rs": "FOO.rs"}）：
  - match_case_mismatch("foo.rs", "bar.rs", &idx) → true
  - match_case_mismatch("baz.rs", "qux.rs", &idx) → false
  - match_case_mismatch("x", "foo.rs", &idx) → true（root 的 lower 命中）
  - match_case_mismatch("a", "b", idx_empty) → false（空 map）

### match_basename
- 拿到：root: &str, index: &PathIndex
- 交出：Vec<String>
- 要做的事：回傳 `index.basename_map.get(root).cloned().unwrap_or_default()`。
- 例子（假設 index.basename_map = {"lib.rs": ["a/lib.rs", "b/lib.rs"]}）：
  - match_basename("lib.rs", &idx) → ["a/lib.rs", "b/lib.rs"]
  - match_basename("x.rs", &idx) → []

### match_suffix_shorthand
- 拿到：root: &str, index: &PathIndex
- 交出：bool
- 要做的事：若 `!root.contains('/')` 回傳 false；否則回傳 `index.scanned_sorted.iter().any(|f| f.as_str() != root && f.as_str().ends_with(format!("/{}", root).as_str()))`。
- 例子（假設 index.scanned_sorted = ["x/a/b.rs"]）：
  - match_suffix_shorthand("a/b.rs", &idx) → true
  - match_suffix_shorthand("z/b.rs", &idx) → false
  - match_suffix_shorthand("b.rs", &idx) → false（無斜線）
  - match_suffix_shorthand("x/a/b.rs", &idx) → false（只有完全等於自己那一條時不算）

### resolve_one_ref
- 拿到：spec_uri: &str, raw_ref: &str, index: &PathIndex, placeholder_prefixes: &[String]
- 交出：PathClass
- 要做的事：若 `is_placeholder_ref(raw_ref, placeholder_prefixes)` 回傳 `PathClass::Placeholder`；`let rel = join_spec_relative(spec_uri, raw_ref)`；`let root = normalize_rel_path(raw_ref)`；若 `let Some(c) = resolve_exact(&rel, index)` 回傳 `c`；若 `let Some(c) = resolve_exact(&root, index)` 回傳 `c`；若 `match_case_mismatch(&rel, &root, index)` 回傳 `PathClass::CaseMismatch`；若 `!root.contains('/')` 則 `let hits = match_basename(&root, index)`，若 `hits.len() == 1` 回傳 `PathClass::Resolved(hits.into_iter().next().unwrap())`，若 `hits.len() > 1` 回傳 `PathClass::Ambiguous`；`else if match_suffix_shorthand(&root, index)` 回傳 `PathClass::Shorthand`；最後回傳 `PathClass::Missing`。
- 例子（共用 canonical index：scanned_set = {"src/lib.rs", "src/util/helpers.rs", "docs/guide.md"}；scanned_sorted = ["docs/guide.md", "src/lib.rs", "src/util/helpers.rs"]；basename_map = {"lib.rs": ["src/lib.rs"], "helpers.rs": ["src/util/helpers.rs"], "guide.md": ["docs/guide.md"]}；lower_map = 三條原字串自映射；excluded_files_set = {}；excluded_dirs = ["vendor"]）：
  - resolve_one_ref("docs/spec.md", "<x>", &idx, &[]) → PathClass::Placeholder   // (a)
  - resolve_one_ref("docs/spec.md", "guide.md", &idx, &[]) → PathClass::Resolved("docs/guide.md".to_string())   // (b) rel 命中
  - resolve_one_ref("docs/spec.md", "src/lib.rs", &idx, &[]) → PathClass::Resolved("src/lib.rs".to_string())   // (c) root 命中
  - resolve_one_ref("spec.md", "vendor/x", &idx, &[]) → PathClass::Excluded   // (c) root 落在 excluded_dirs
  - resolve_one_ref("spec.md", "SRC/lib.rs", &idx, &[]) → PathClass::CaseMismatch   // (d) lower_map 有 "src/lib.rs"
  - resolve_one_ref("docs/spec.md", "lib.rs", &idx, &[]) → PathClass::Resolved("src/lib.rs".to_string())   // (e) basename 唯一命中
  - resolve_one_ref("docs/spec.md", "util/helpers.rs", &idx, &[]) → PathClass::Shorthand   // (f) 尾端 "/util/helpers.rs"
  - resolve_one_ref("docs/spec.md", "lib", &idx, &[]) → PathClass::Missing   // (g)
  - resolve_one_ref("docs/spec.md", "lib.rs", &ambiguous_idx, &[]) → PathClass::Ambiguous   // (e) >1 命中（ambiguous_idx.basename_map["lib.rs"] = ["a/lib.rs","b/lib.rs"]）

### classify_refs
- 拿到：spec_uri: &str, raw_refs: &[String], index: &PathIndex, placeholder_prefixes: &[String]
- 交出：RefBuckets
- 要做的事：宣告 5 個空 `Vec<String>`：`resolved, excluded, placeholder, unresolved, missing`；`for raw in raw_refs` 迴圈：`match resolve_one_ref(spec_uri, raw, index, placeholder_prefixes) { PathClass::Resolved(p) => resolved.push(p), PathClass::Excluded => excluded.push(raw.clone()), PathClass::Placeholder => placeholder.push(raw.clone()), PathClass::CaseMismatch | PathClass::Ambiguous | PathClass::Shorthand => unresolved.push(raw.clone()), PathClass::Missing => missing.push(raw.clone()) }`；回傳 `RefBuckets { resolved: sorted_unique(&resolved), excluded: sorted_unique(&excluded), placeholder: sorted_unique(&placeholder), unresolved: sorted_unique(&unresolved), missing: sorted_unique(&missing) }`。
- 例子（同 canonical index，spec_uri = "docs/spec.md"，raw_refs = ["<x>", "guide.md", "src/lib.rs", "vendor/x", "SRC/lib.rs", "lib"]）：
  - classify_refs("docs/spec.md", &["<x>".to_string(), "guide.md".to_string(), "src/lib.rs".to_string(), "vendor/x".to_string(), "SRC/lib.rs".to_string(), "lib".to_string()], &idx, &[]) →
    - resolved: ["docs/guide.md", "src/lib.rs"]
    - excluded: ["vendor/x"]
    - placeholder: ["<x>"]
    - unresolved: ["SRC/lib.rs"]
    - missing: ["lib"]
  - classify_refs("spec.md", &[], &idx, &[]) → RefBuckets { resolved: [], excluded: [], placeholder: [], unresolved: [], missing: [] }
  - 排序去重範例：raw_refs = ["src/lib.rs", "src/lib.rs"]（spec_uri = "spec.md"）→ resolved: ["src/lib.rs"]（dedup via sorted_unique）

---

## Requirement Coverage
- 1: normalize_rel_path, join_spec_relative
- 2: is_placeholder_ref
- 3: build_path_index, is_excluded_path
- 4: resolve_exact, match_case_mismatch, match_basename, match_suffix_shorthand, resolve_one_ref
- 5: classify_refs
