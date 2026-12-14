# Zhiyilink

> Zhiyi（執藝）— 出自《左傳·襄公十四年》：「工執藝事以諫」
> "Craftspeople hold fast to their craft to keep things in check."

[English](README.md) | 繁體中文

**規格的型別檢查器（Type-checker for Specs）** — 單一靜態 Rust 執行檔、零 LLM、完全決定性的規格 ↔ 程式碼偏移檢查工具。

毫秒級掃描 Markdown / TOML 規格與 Python / Rust / TOML 程式碼，建立以邏輯識別（logical FQN）為鍵的連結地圖（`.zhiyilink.json`），並給出保守驗證（fail-closed）的判定結果——不用重寫既有文件，也不必在檢查迴圈裡呼叫模型。

## 安裝

**預編譯靜態執行檔**（免 Python、免 Rust，最適合 CI 與 AI Sandbox；完整平台見 [Releases](https://github.com/Kai-Li-Solo-Dev/Zhiyilink/releases)）：

```bash
curl -sLO https://github.com/Kai-Li-Solo-Dev/Zhiyilink/releases/latest/download/zhiyilink-linux-x86_64-musl.tar.gz
tar -xzf zhiyilink-linux-x86_64-musl.tar.gz && ./zhiyilink --help
```

**PyPI**（Linux / macOS / Windows 預編譯 wheel）或 **Cargo**：

```bash
pip install zhiyilink
# 或從原始碼編譯：cargo build --release
```

## 快速開始

```bash
zhiyilink scan .              # 1. 建立基準連結地圖（.zhiyilink.json）
zhiyilink check . --json      # 2. 檢查偏移（結束碼：0 全過、1 有異常、2 錯誤）
zhiyilink guide .             # 3. 列出高價值未連結規則
zhiyilink clear .             # 4. 清除基準檔
```

> 結束碼 `0` 代表既有已連結的規格都已證明一致；尚未建立連結的規格請查看 `counts.unlinked_specs` 與 `counts.added`。

## GitHub Actions

<!-- @link: Cargo.toml -->
```yaml
- uses: actions/checkout@v4
- uses: Kai-Li-Solo-Dev/Zhiyilink@v0.2.5
  with:
    path: .
    command: check
```

## 5 種判定結果（Verdicts）

| 判定 | 意義 |
|---|---|
| `Clean` | 已證明一致：兩端都存在、無遺漏或歧義引用、所有 12 碼 `norm_hash` 完全吻合 |
| `Suspect` | 兩端仍相連，但程式碼或規格內容已有變動 |
| `Orphan` | 已連結的規格、目標符號/檔案，或引用的檔案已消失 |
| `Lost` | 兩端都還在，但連結目標集合改變（例如函式改名） |
| `Undecided` | 無法證明 `Clean`（檔案無法讀取/過大/二進位，或引用有大小寫不符/歧義） |

## 設定檔與 Markdown 指令

可選設定檔 `zhiyilink.toml`（預設已排除 `.git`、`node_modules`、`target`、`dist`、`build`、`__pycache__`、`.venv`、`LICENSE*`、`CHANGELOG*` 與 `.zhiyilink.json`）：

```toml
[scope]
spec_globs = ["*.md", "docs/**/*.md", "*.toml.example"]
exclude_dirs = ["vendor", "generated"]
exclude_files = ["NOTES.md"]
placeholder_prefixes = ["example/"]
max_depth = 6
```

Markdown 明確指令：
- `<!-- @link: src/config.py::Limits -->` — 明確將文字規則連到指定符號或檔案
- `<!-- @ignore -->` — 將純說明段落標為不參與綁定

*雜湊邊界*：`norm_hash` 會忽略 UTF-8 BOM、CRLF/LF 換行差異與每行尾端空白，同時保留縮排與字串內空白（內建輕量 reader 不解析完整語言 AST；若需字串常值層級的行尾空白敏感度，可透過外部 stdin/stdout JSON reader 擴充）。

## 真實專案實測（v0.2 Release 執行檔）

單一靜態 Rust 執行檔、零 LLM，實測 10 個開源專案全程 0 當機：

| 專案 | 完整掃描 | Proven Clean | Undecided | Guide 項目 |
|---|---:|---:|---:|---:|
| `zhiyilink` | **15 ms** | 18 | 21 | 46 |
| `pallets/flask` | **15 ms** | 0 | 0 | 2 |
| `encode/httpx` | **26 ms** *(比 v0.1 快 15.4 倍)* | 60 | 3 | 32 |
| `BurntSushi/ripgrep` | **57 ms** *(比 v0.1 快 14.4 倍)* | 27 | 7 | 20 |
| `sharkdp/bat` | **66 ms** | 33 | 1 | 45 |
| `PyO3/pyo3` | **487 ms** *(比 v0.1 快 13.8 倍)* | 215 | 12 | 57 |
| `fastapi/fastapi` *（15,168 條規格）* | **7,309 ms** | 3,489 | 625 | 1,097 |

## 架構與授權

7 個純 Rust 單元（每單元 ≤ 20 函式、0 複雜度例外），全程透過 [Zhiyi](https://github.com/Kai-Li-Solo-Dev/Zhiyi) 工程流程建置驗證——詳見 [structure_map.md](structure_map.md)。

採用 **Apache-2.0** 授權。
