# design.md — guide_rust

Satellite Fix Guide ranker and Markdown renderer. Pure `std` only, zero I/O.
All upstream types (`Part`, `LinkRecord`, `sorted_unique`) are already inlined by Zhiyi; never redeclare them and never write `use crate::...`.

## Functions

### strip_urls
- 拿到：`text: &str`
- 交出：`String`
- 要做的事：split `text` on whitespace via `split_whitespace()`; filter out any token whose `starts_with("http://")` or `starts_with("https://")` is true; collect remaining tokens into `Vec<&str>`; join with a single `" "`; return the resulting `String`.
- 例子：`strip_urls("see https://x.com must")` -> `"see must"`; `strip_urls("")` -> `""`; `strip_urls("http://a http://b")` -> `""`.

### has_normative_signal
- 拿到：`text: &str`
- 交出：`bool`
- 要做的事：let `s = strip_urls(text)`; if `s.contains(k)` for any `k` in the Chinese keyword array `["必須","禁止","不可","不得","一律","超過","上限","下限","預設"]` return `true`; let `lower = s.to_lowercase()`; if `lower.contains(k)` for any `k` in the English keyword array `["must not","forbidden","must","shall","never","always","required","default","limit","timeout","at most","at least","up to"]` return `true`; otherwise return `false`.
- 例子：`has_normative_signal("必須")` -> `true`; `has_normative_signal("MUST")` -> `true`; `has_normative_signal("hello")` -> `false`; `has_normative_signal("https://x.com/must")` -> `false`.

### has_numeric_limit
- 拿到：`text: &str`
- 交出：`bool`
- 要做的事：let `s = strip_urls(text)`; define Chinese unit array `["分鐘","小時","行","次","秒","天","處","個","%"]` and English unit array `["seconds","minutes","hours","retries","bytes","sec","min","days","mib","kb","gb","ms","mb"]`; let `idx = 0`; loop while `idx < s.len()`: let `rest = &s[idx..]`; count `digits = rest.chars().take_while(|c| c.is_ascii_digit()).count()`; if `digits == 0` then advance `idx` by the byte length of the next char (`rest.chars().next().map(|c| c.len_utf8()).unwrap_or(1)`) and continue; let `after = &rest[digits..]`; let `trimmed = after.trim_start_matches(' ')`; if any Chinese unit `u` satisfies `trimmed.starts_with(u)` return `true`; let `lower = trimmed.to_lowercase()`; if any English unit `u` satisfies `lower.starts_with(u)` AND the byte at `lower.as_bytes().get(u.len())` is either absent or not `is_ascii_alphabetic()` return `true`; advance `idx += digits`; end loop; return `false`.
- 例子：`has_numeric_limit("5 分鐘")` -> `true`; `has_numeric_limit("10ms")` -> `true`; `has_numeric_limit("10 ms")` -> `true`; `has_numeric_limit("10msx")` -> `false`; `has_numeric_limit("abc")` -> `false`.

### classify_guide_signals
- 拿到：`text: &str`, `include_all: bool`
- 交出：`Vec<String>`
- 要做的事：let `out: Vec<String> = Vec::new()`; if `has_normative_signal(text)` push `"normative_rule".to_string()`; if `has_numeric_limit(text)` push `"numeric_limit".to_string()`; if `out.is_empty() && include_all` push `"unlinked".to_string()`; return `out`.
- 例子：`classify_guide_signals("必須", false)` -> `["normative_rule"]`; `classify_guide_signals("5 分鐘", false)` -> `["numeric_limit"]`; `classify_guide_signals("hello", true)` -> `["unlinked"]`; `classify_guide_signals("hello", false)` -> `[]`; `classify_guide_signals("https://x.com/must", false)` -> `[]`; `classify_guide_signals("see https://x.com must", false)` -> `["normative_rule"]`.

### flush_ascii_word
- 拿到：`buf: &mut String`, `out: &mut Vec<String>`
- 交出：`()`
- 要做的事：兩趟扁平迴圈（nesting <= 2, paths <= 6）：`let stop = ["the","and","for","with","this","that","from","not","file","path","text","data","true","false","none","return","readme","docs","guide"];`；第 1 趟建 `let mut norm = String::new(); let mut prev_lower = false;` 對 `ch in buf.chars()`：若 `ch.is_ascii_uppercase() && prev_lower` 先 `norm.push('_')`，再 `norm.push(ch.to_ascii_lowercase())`，設 `prev_lower = ch.is_ascii_lowercase()`；第 2 趟對 `w in norm.split('_')`：若 `w.len() >= 3 && !stop.contains(&w)` 則 `out.push(w.to_string())`；最後 `buf.clear()`。
- 例子：`flush_ascii_word(&mut "fooBar".to_string(), &mut out)` -> `out == ["foo","bar"]`; `flush_ascii_word(&mut "the".to_string(), &mut out)` -> `out == []`; `flush_ascii_word(&mut "".to_string(), &mut out)` -> `out == []`.

### flush_cjk_bigrams
- 拿到：`cjk: &mut Vec<char>`, `out: &mut Vec<String>`
- 交出：`()`
- 要做的事：if `cjk.len() >= 2` then for each `w` in `cjk.windows(2)` push `format!("{}{}", w[0], w[1])` to `out`; call `cjk.clear()`.
- 例子：`flush_cjk_bigrams(&mut vec!['必','須'], &mut out)` -> `out == ["必須"]`; `flush_cjk_bigrams(&mut vec!['必'], &mut out)` -> `out == []`.

### tokenize_text
- 拿到：`text: &str`
- 交出：`Vec<String>`
- 要做的事：let `out: Vec<String> = Vec::new()`, `buf = String::new()`, `cjk: Vec<char> = Vec::new()`; for each `ch` in `text.chars()`: let `is_cjk = ('\u{4e00}'..='\u{9fff}').contains(&ch)`; if `is_cjk` then call `flush_ascii_word(&mut buf, &mut out)` and push `ch` to `cjk`; else if `ch.is_ascii_alphanumeric() || ch == '_'` then call `flush_cjk_bigrams(&mut cjk, &mut out)` and push `ch` to `buf`; else call `flush_ascii_word(&mut buf, &mut out)` and `flush_cjk_bigrams(&mut cjk, &mut out)`; after the loop call both flush helpers once more; return `sorted_unique(&out)`.
- 例子：`tokenize_text("fooBar_baz")` -> `["bar","baz","foo"]`; `tokenize_text("必須foo")` -> `["foo","必須"]`; `tokenize_text("the and")` -> `[]`; `tokenize_text("")` -> `[]`.

### prefix_stems
- 拿到：`tokens: &[String]`
- 交出：`Vec<String>`
- 要做的事：let `out: Vec<String> = Vec::new()`; for each `t` in `tokens`: if `t.len() >= 4 && t.is_ascii()` push `t[..4].to_string()` to `out`; return `sorted_unique(&out)`.
- 例子：`prefix_stems(&["hello".to_string(),"hi".to_string(),"abcd".to_string()])` -> `["abcd","hell"]`; `prefix_stems(&[])` -> `[]`.

### overlap_count
- 拿到：`a: &[String]`, `b: &[String]`
- 交出：`usize`
- 要做的事：build `set: HashSet<&str> = a.iter().map(|s| s.as_str()).collect()`; return `b.iter().filter(|s| set.contains(s.as_str())).count()`.
- 例子：`overlap_count(&["a".to_string(),"b".to_string()], &["b".to_string(),"c".to_string()])` -> `1`; `overlap_count(&[], &["x".to_string()])` -> `0`.

### score_code_part
- 拿到：`spec_tokens: &[String]`, `ctx_tokens: &[String]`, `ctx_prefixes: &[String]`, `spec_literals: &[String]`, `part: &Part`
- 交出：`usize`
- 要做的事：let `code_tokens = tokenize_text(&format!("{} {} {}", part.id, part.uri, part.symbols.join(" ")))`; let `code_prefixes = prefix_stems(&code_tokens)`; let `filtered: Vec<String> = spec_literals.iter().filter(|l| *l != "0" && *l != "1" && *l != "2").cloned().collect()`; return `4 * overlap_count(spec_tokens, &code_tokens) + 5 * overlap_count(ctx_tokens, &code_tokens) + 3 * overlap_count(ctx_prefixes, &code_prefixes) + 2 * overlap_count(&filtered, &part.literals)`.
- 例子：`spec_tokens=["foo"]`, `ctx_tokens=["foo"]`, `ctx_prefixes=["foo"]`, `spec_literals=["42"]`, `part = Part { id: "foo_bar", uri: "src/x.rs", symbols: vec!["baz"], literals: vec!["42"], ..Default::default() }` -> `11` (4*1 + 5*1 + 3*0 + 2*1).

### rank_candidates
- 拿到：`spec_part: &Part`, `spec_text: &str`, `code_parts: &[Part]`, `top_k: usize`
- 交出：`Vec<GuideCandidate>`
- 要做的事：let `spec_tokens = tokenize_text(spec_text)`; let `ctx_tokens = tokenize_text(&format!("{} {}", spec_part.id, spec_part.uri))`; let `ctx_prefixes = prefix_stems(&ctx_tokens)`; let `mut scored: Vec<GuideCandidate> = Vec::new()`; for each `part` in `code_parts`: let `score = score_code_part(&spec_tokens, &ctx_tokens, &ctx_prefixes, &spec_part.literals, part)`; if `score > 0` push `GuideCandidate { fqn: part.id.clone(), uri: part.uri.clone(), line: part.start_line, score }`; if `scored.is_empty()` return `scored`; sort `scored` with `sort_by(|a, b| b.score.cmp(&a.score).then(a.fqn.cmp(&b.fqn)))`; let `top_score = scored[0].score`; let `top_tied = scored.iter().take_while(|c| c.score == top_score).count()`; if `top_tied > 3` return `Vec::new()` (suppress uninformative wide top-rank flat ties while preserving small 2–3 symbol ties and clear top winners); call `scored.truncate(top_k.max(1))`; return `scored`. (Flat control flow: nesting <= 2, paths <= 5, lines <= 30.)
- 例子：`spec_part = Part { id: "s", uri: "a.md", literals: vec![], ..Default::default() }`, `spec_text = "foo"`, `code_parts = [Part { id: "foo", uri: "b.rs", start_line: 5, ..Default::default() }, Part { id: "zzz", uri: "c.rs", start_line: 9, ..Default::default() }]`, `top_k = 5` -> `[GuideCandidate { fqn: "foo", uri: "b.rs", line: 5, score: 4 }]`; 2–3 tied symbols at score 12 -> preserved; 4+ symbols tied at `top_score` (e.g., 5 unrelated symbols all at score 12) -> `[]`.

### make_preview
- 拿到：`text: &str`
- 交出：`String`
- 要做的事：let `collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ")`; if `collapsed.chars().count() > 160` then let `s: String = collapsed.chars().take(160).collect()`; push `"..."` to `s`; return `s`; else return `collapsed`.
- 例子：`make_preview("  hello   world  ")` -> `"hello world"`; `make_preview(&"a".repeat(200))` -> `"a"*160 + "..."`; `make_preview("")` -> `""`.

### build_guide_items
- 拿到：`spec_parts: &[Part]`, `links: &[LinkRecord]`, `code_parts: &[Part]`, `spec_texts: &HashMap<String, String>` (may not contain a given `spec.id`), `include_all: bool`, `top_k: usize`
- 交出：`Vec<GuideItem>`
- 要做的事：let `unlinked: HashSet<&str> = links.iter().filter(|l| l.status == "unlinked").map(|l| l.spec_id.as_str()).collect()`; let `out: Vec<GuideItem> = Vec::new()`; for each `spec` in `spec_parts`: if `!unlinked.contains(spec.id.as_str())` continue; let `text = spec_texts.get(&spec.id).map(|s| s.as_str()).unwrap_or("")`; let `signals = classify_guide_signals(text, include_all)`; if `signals.is_empty()` continue; let `candidates = rank_candidates(spec, text, code_parts, top_k)`; push `GuideItem { spec_id: spec.id.clone(), spec_uri: spec.uri.clone(), start_line: spec.start_line, signals, preview: make_preview(text), candidates }`; return `out`.
- 例子：`spec_parts = [Part { id: "s1", uri: "a.md", start_line: 3, ..Default::default() }]`, `links = [LinkRecord { spec_id: "s1".to_string(), spec_uri: "a.md".to_string(), status: "unlinked".to_string(), rule_id: None, spec_hash: None, targets: Vec::new(), missing_refs: Vec::new(), unresolved_refs: Vec::new() }]`, `code_parts = []`, `spec_texts = {"s1": "必須 foo"}`, `include_all = false`, `top_k = 5` -> `[GuideItem { spec_id: "s1", spec_uri: "a.md", start_line: 3, signals: ["normative_rule"], preview: "必須 foo", candidates: [] }]`.

### render_fix_guide
- 拿到：`repo_name: &str`, `items: &[GuideItem]`, `max_items: usize`
- 交出：`String`
- 要做的事：let `mut out = format!("# Fix Guide: {}\n\n", repo_name)`; if `items.is_empty()` then push `"No unlinked high-value rules found.\n"` and return `out`; let `limit = if max_items == 0 { items.len() } else { max_items.min(items.len()) }`; push `format!("Found {} unlinked high-value rule(s).\n\n", items.len())`; for each `(i, item)` in `items.iter().take(limit).enumerate()`: push `format!("{}. `{}` — `{}:L{}` [{}]\n   > {}\n", i + 1, item.spec_id, item.spec_uri, item.start_line, item.signals.join(", "), item.preview)`; if `item.candidates.is_empty()` push `"   *(none — likely policy/doc-only -> consider `<!-- @ignore -->`)*\n\n"` else for each `c` in `&item.candidates` push `format!("   - `{}` — `{}:L{}` (score {})\n", c.fqn, c.uri, c.line, c.score)` followed by `"\n"`; if `items.len() > limit` push `format!("... and {} more items.\n", items.len() - limit)`; return `out`.
- 例子：`render_fix_guide("myrepo", &[], 5)` → `"# Fix Guide: myrepo\n\nNo unlinked high-value rules found.\n"`。

## Requirement Coverage
- 1: strip_urls, has_normative_signal, has_numeric_limit, classify_guide_signals
- 2: flush_ascii_word, flush_cjk_bigrams, tokenize_text, prefix_stems
- 3: overlap_count, score_code_part, rank_candidates
- 4: make_preview, build_guide_items
- 5: render_fix_guide
