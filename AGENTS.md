# AGENTS.md — XlsxRefine AI (Cross-Platform Intelligent Excel Cleaner & Agent)

## 1. PROJECT IDENTITY & NON-NEGOTIABLE ENGINEERING RULES

You are building **XlsxRefine AI**, a production-grade, real-world spreadsheet inspection, cleaning, restructuring, and formatting system powered by an autonomous AI Agent.

### Core Architectural Mandate
1. **ZERO MOCKS OR PLACEHOLDERS**: Every module, API client, spreadsheet parser, formula handler, token counter, CLI command, and Android Jetpack Compose screen must be 100% functional, compilable, and backed by real libraries and real persistence. Never leave `TODO` stubs or fake responses.
2. **SHARED NATIVE CORE (SINGLE SOURCE OF TRUTH)**:
   - Business logic, `.xlsx` reading/writing/styling, semantic profiling, AI provider adapters, agent tool-calling loop, and SQLite token analytics **MUST** reside in a shared **Rust core crate (`core/`)**.
   - **Linux & macOS CLI (`cli/`)** compiles directly against `core/` into a standalone static/native binary.
   - **Android APK (`android/`)** binds to `core/` via **Mozilla UniFFI (`uniffi-rs`)** compiled with `cargo-ndk` into `.so` JNI libraries, consumed natively by **Kotlin + Jetpack Compose**.
3. **DETERMINISTIC EXECUTION + AI REASONING (NO LLM DATA HALLUCINATION)**:
   - Never ask an LLM to rewrite an entire Excel table as raw CSV/JSON text (which corrupts formulas, loses cell styles, and overflows context windows on large files).
   - Instead, the AI Agent **inspects** workbook metadata/samples via structured tools and emits a **Deterministic Transformation Plan (`TransformPlan`)** composed of typed operations executed safely by the Rust spreadsheet engine with dry-run diff previews and automatic `.bak` snapshots.

---

## 2. MONOREPO DIRECTORY STRUCTURE

Create and maintain this exact workspace layout:

```text
xlsxrefine-ai/
├── AGENTS.md                          # This specification file
├── Cargo.toml                         # Rust workspace root (members: core, cli)
├── scripts/
│   ├── build-cli.sh                   # Cross-platform Linux/macOS release build script
│   └── build-android-libs.sh          # cargo-ndk + uniffi-bindgen Kotlin generator
├── core/                              # Shared Rust Core Engine (xlsxrefine-core)
│   ├── Cargo.toml
│   ├── build.rs                       # UniFFI scaffolding build script
│   └── src/
│       ├── lib.rs                     # Public API + UniFFI exports
│       ├── error.rs                   # Unified typed error hierarchy (thiserror)
│       ├── excel/
│       │   ├── mod.rs
│       │   ├── profiler.rs            # Deep sheet structure, header, type & anomaly detector
│       │   ├── operations.rs          # Deterministic TransformOp definitions
│       │   ├── executor.rs            # Safe workbook mutator (umya-spreadsheet) + diff generator
│       │   └── formatter.rs           # Auto-width, styles, freeze panes, print setup
│       ├── providers/
│       │   ├── mod.rs                 # LlmProvider trait & unified streaming/tool types
│       │   ├── openai_codex.rs        # OpenAI / Codex API + optional local `codex` CLI bridge
│       │   ├── claude_code.rs         # Anthropic Messages API + optional local `claude` CLI bridge
│       │   ├── agnes_ai.rs            # Agnes AI Gateway (apihub.agnes-ai.com/v1)
│       │   └── openrouter.rs          # OpenRouter API + live /api/v1/models pricing sync
│       ├── agent/
│       │   ├── mod.rs
│       │   ├── tools.rs               # JSON Schema tool definitions & tool dispatcher
│       │   ├── prompts.rs             # System prompts & Indonesian/English domain heuristics
│       │   └── runner.rs              # Multi-turn agent loop with budget/step guardrails
│       └── analytics/
│           ├── mod.rs
│           ├── db.rs                  # SQLite ledger (rusqlite bundled) for token & cost logs
│           ├── pricing.rs             # Per-model input/cached/reasoning/output pricing table
│           └── reporter.rs            # Aggregations, efficiency metrics & ASCII/JSON reports
├── cli/                               # Native CLI for Linux & macOS (xlsxrefine)
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs                    # clap CLI entrypoint
│       ├── commands/
│       │   ├── inspect.rs             # Deep workbook health & schema report
│       │   ├── clean.rs               # Interactive or autonomous AI cleaning + diff confirm
│       │   ├── chat.rs                # Multi-turn interactive Excel agent REPL
│       │   ├── usage.rs               # Token & cost analytics CLI dashboard
│       │   └── config.rs              # API key & provider configuration (~/.xlsxrefine/)
│       └── ui/
│           ├── diff_view.rs           # Terminal cell-diff renderer
│           └── charts.rs              # Terminal ASCII bar charts for token usage
└── android/                           # Android APK (Kotlin + Jetpack Compose)
    ├── build.gradle.kts
    ├── settings.gradle.kts
    ├── gradle/libs.versions.toml
    └── app/
        ├── build.gradle.kts           # Compose Material3, Navigation, Security-Crypto, JNA
        └── src/main/
            ├── AndroidManifest.xml
            ├── jniLibs/               # Generated by scripts/build-android-libs.sh
            └── java/com/xlsxrefine/app/
                ├── MainActivity.kt
                ├── XlsxRefineApp.kt
                ├── data/
                │   ├── NativeBridge.kt        # Wrapper around UniFFI generated bindings
                │   └── SecureKeyStore.kt      # EncryptedSharedPreferences for API keys
                ├── domain/
                │   └── Models.kt
                └── ui/
                    ├── theme/Theme.kt
                    ├── navigation/AppNavHost.kt
                    ├── screens/
                    │   ├── HomeScreen.kt          # SAF .xlsx picker, recent files, quick actions
                    │   ├── InspectorScreen.kt     # Sheet tabs, schema health, anomaly badges
                    │   ├── AgentChatScreen.kt     # AI Agent chat, tool execution trace, diff modal
                    │   ├── SheetPreviewScreen.kt  # 2D lazy grid comparing Before vs After cells
                    │   ├── TokenAnalyticsScreen.kt# Token & cost breakdown charts + session logs
                    │   └── SettingsScreen.kt      # Provider selector (Codex, Claude, Agnes, OpenRouter)
                    └── viewmodels/
                        ├── WorkbookViewModel.kt
                        └── AnalyticsViewModel.kt
```

---

## 3. TECHNOLOGY STACK & DEPENDENCY VERSIONS

### Rust Workspace (`core/` & `cli/`)
- **Rust Edition**: `2021` (MSRV `1.78+`)
- **Spreadsheet Engine**:
  - `calamine = "0.26"` (fast inspection, formula/raw value reading across `.xlsx`, `.xls`, `.xlsm`, `.ods`)
  - `umya-spreadsheet = "2.1"` (full `.xlsx` read/write, merged cells, styles, fonts, borders, fills, number formats, column widths, row heights, freeze panes, formulas)
- **Async & HTTP**: `tokio = { version = "1", features = ["full"] }`, `reqwest = { version = "0.12", features = ["json", "stream", "rustls-tls"] }` (use `rustls-tls` so Android NDK cross-compilation avoids OpenSSL linking issues!)
- **Serialization & Schema**: `serde = { version = "1", features = ["derive"] }`, `serde_json = "1"`, `chrono = { version = "0.4", features = ["serde"] }`, `regex = "1"`
- **Database**: `rusqlite = { version = "0.32", features = ["bundled"] }` (compiles SQLite from C source cleanly on Linux, macOS, and Android NDK)
- **FFI Bridge**: `uniffi = { version = "0.28", features = ["cli"] }`
- **CLI UI**: `clap = { version = "4", features = ["derive", "env"] }`, `comfy-table = "7"`, `indicatif = "0.17"`, `crossterm = "0.28"`, `dialoguer = "0.11"`

### Android APK (`android/`)
- **Language**: Kotlin `2.0.21`, AGP `8.7.2`, Compile/Target SDK `35`, Min SDK `26`
- **UI**: Jetpack Compose BOM `2024.12.01`, Material 3, Material Icons Extended, Navigation Compose
- **FFI Runtime**: `net.java.dev.jna:jna:5.15.0@aar` (required by UniFFI Kotlin bindings)
- **Security**: `androidx.security:security-crypto:1.1.0-alpha06` for API keys

---

## 4. CORE SPECIFICATION A: DEEP EXCEL PROFILER & DETERMINISTIC CLEANER (`core/src/excel/`)

### 4.1 Deep Workbook Profiler (`profiler.rs`)
When any `.xlsx` file is loaded, generate a `WorkbookProfile` JSON structure containing:
1. **Workbook Metadata**: File size, sheet count, sheet names, visibility (`Visible` / `Hidden`), total used rows/columns per sheet.
2. **Structural & Header Intelligence**:
   - Scan rows `1..=25` to distinguish **Preamble/Title Banner rows** (e.g., `"LAPORAN PENJUALAN PT MAJU JAYA"` in merged `A1:H1`), **Multi-row/Merged Headers** (e.g., `Row 4: "Periode"` merged across `D4:E4` with `Row 5: "Mulai" | "Selesai"`), **Primary Data Table** (`start_row..=end_row`), and **Footer/Summary rows** (`Total`, `Grand Total`, `Subtotal`).
   - Record all merged cell coordinates (`merged_ranges: Vec<String>`).
3. **Per-Column Semantic & Statistical Profile**:
   - Column letter (`A`, `B`...), inferred canonical header name, sample non-null values (up to 8 representative samples).
   - Detected semantic type: `Integer`, `Decimal`, `Currency(IDR|USD|EUR|Other)`, `Date(ISO|DMY|MDY|IndoText)`, `PhoneNumber`, `NationalIdOrCode` (e.g., NIK, SKU, Invoice ID with leading zeros), `Email`, `Boolean`, `Formula`, `FreeText`, `Mixed`.
   - Null/empty count, unique count, duplicate count, outlier/format-mismatch examples.
4. **Anomaly & Messiness Audit (`SheetIssue[]`)**:
   - `MergedHeaderCells`: Merged cells inside header/table zone blocking sorting/filtering.
   - `LeadingTrailingWhitespace` / `NonBreakingSpace` (`\u{00A0}`) / `MultipleInternalSpaces`.
   - `InconsistentCasing`: Mixed `UPPER`, `lower`, `Title Case` in categorical columns.
   - `MixedDateFormats`: e.g., `"12/08/2026"`, `"2026-08-12"`, `"12 Agustus 2026"` in one column.
   - `NumbersStoredAsText`: e.g., `"Rp 1.500.000"` or `" 42,500 "` stored as string instead of numeric.
   - `LeadingZeroRisk`: Numeric-looking IDs/phones (`"08123456789"`, `"00124"`) that must be preserved as explicit text (`@`).
   - `DuplicateRows`: Exact duplicates or business-key duplicates.
   - `EmptyRowsOrColumns`: Completely blank separator rows/columns inside the table.
   - `FormulaErrors`: Cells evaluating to or containing `#REF!`, `#DIV/0!`, `#VALUE!`, `#NAME?`, `#N/A`.
   - `UnformattedPresentation`: Missing column widths (`###` truncation), unstyled header, no freeze panes, no AutoFilter.

### 4.2 Deterministic Transformation Operations (`operations.rs` & `executor.rs`)
Implement a tagged enum `TransformOp` (serializable via `serde`) that the AI Agent constructs and `executor.rs` applies deterministically:
1. `UnmergeCells { sheet: String, range: String, fill_strategy: FillStrategy }` (`None`, `RepeatValue`, `FlattenHeaderWithSeparator(String)`).
2. `NormalizeHeaders { sheet: String, header_rows: Vec<u32>, target_row: u32, naming_style: HeaderStyle }` (`TitleCase`, `SnakeCase`, `KeepClean`).
3. `DropRows { sheet: String, rows: Vec<u32> }` and `DropEmptyRowsAndCols { sheet: String, preserve_preamble: bool }`.
4. `CleanTextColumn { sheet: String, column: String, trim: bool, collapse_spaces: bool, remove_non_printable: bool, case_transform: Option<CaseTransform> }`.
5. `StandardizeDateColumn { sheet: String, column: String, input_hints: Vec<String>, excel_number_format: String }` — Must parse ISO dates, `DD/MM/YYYY`, `MM/DD/YYYY`, Excel serial integers, and **Indonesian month names** (`Januari`/`Jan`, `Februari`/`Feb`, `Maret`/`Mar`, `April`/`Apr`, `Mei`, `Juni`/`Jun`, `Juli`/`Jul`, `Agustus`/`Agu`/`Ags`, `September`/`Sep`, `Oktober`/`Okt`, `November`/`Nov`, `Desember`/`Des`).
6. `StandardizeNumericColumn { sheet: String, column: String, strip_currency_symbols: bool, decimal_separator: char, thousand_separator: char, excel_number_format: String }`.
7. `PreserveAsTextColumn { sheet: String, column: String, normalize_phone_prefix: Option<String> }` — Forces `@` text format so IDs/NIK/phone numbers never lose leading zeros.
8. `FillMissingValues { sheet: String, column: String, strategy: MissingStrategy }` (`ForwardFill`, `Constant(String)`, `NumericZero`).
9. `DeduplicateRows { sheet: String, key_columns: Vec<String>, keep: KeepStrategy }` (`First`, `Last`, `MostNonEmpty`).
10. `FixOrInsertFormula { sheet: String, cell_or_range: String, formula: String }` — Validates Excel formula syntax starting with `=`.
11. `StyleAndLayoutTable { sheet: String, header_row: u32, table_end_row: u32, theme: TableTheme, auto_fit_columns: bool, freeze_header: bool, enable_autofilter: bool, landscape_fit_page: bool }`.

### 4.3 Dry-Run & Diff Engine (`executor.rs`)
- Every execution first clones the `Spreadsheet` in memory, runs the `TransformPlan`, and produces a `TransformDiffReport`:
  - Total cells modified, rows removed, columns standardized, formulas preserved/added.
  - Up to 100 concrete `CellDiff { sheet, coord, old_value, new_value, old_format, new_format, reason }` samples so the user can inspect exact changes before saving.
- On commit, save a timestamped backup (`<filename>.bak.<timestamp>.xlsx`) unless disabled, then write the final `.xlsx`.

---

## 5. CORE SPECIFICATION B: AI AGENT & FUNCTION CALLING (`core/src/agent/`)

### 5.1 Agent Tools (`tools.rs`)
Expose these exact JSON-Schema tools to the active LLM provider:
1. `inspect_workbook_profile`: Returns the full `WorkbookProfile` (sheets, structure, column statistics, detected anomalies).
2. `read_sheet_slice`: Parameters `{ sheet: String, start_row: u32, end_row: u32, columns: Option<Vec<String>> }`. Returns cell values, data types, and formulas for targeted inspection (capped at 60 rows per call to protect token budget).
3. `analyze_column_values`: Parameters `{ sheet: String, column: String, top_n: u32 }`. Returns frequency distribution, regex mismatches, null ratio, and min/max values.
4. `search_workbook`: Parameters `{ sheet: Option<String>, query: String, is_regex: bool }`. Finds matching cells and coordinates.
5. `preview_transform_plan`: Parameters `{ summary: String, operations: Vec<TransformOp> }`. Executes a dry-run in memory and returns `TransformDiffReport` + any validation warnings.
6. `commit_transform_plan`: Parameters `{ plan_id: String }`. Applies the validated plan (in interactive mode, pauses for user confirmation unless `--yes` / auto-apply is enabled).

### 5.2 Agent Execution Loop (`runner.rs`)
- Enforce max iterations (`default: 12 steps`) and configurable max token/cost budget guardrail per run.
- Stream assistant reasoning/status events (`AgentEvent::Thinking`, `AgentEvent::ToolCallStarted`, `AgentEvent::ToolCallCompleted`, `AgentEvent::DiffReady`, `AgentEvent::FinalSummary`) via callback/channel to both CLI and Android UI.
- After every single LLM API response, immediately record exact token metrics into `analytics::db`.

---

## 6. CORE SPECIFICATION C: MULTI-PROVIDER AI ADAPTERS (`core/src/providers/`)

Implement a unified `LlmProvider` trait supporting streaming, tool calling (`tools` + `tool_choice`), and normalized `TokenUsage` extraction across all 4 required providers:

### Provider 1: OpenAI / Codex (`openai_codex.rs`)
- **Mode A — Direct API (`OPENAI_API_KEY`)**:
  - Endpoint: `https://api.openai.com/v1/chat/completions` (and `/v1/responses` support).
  - Default models: `gpt-5.3-codex`, `codex-mini-latest`, `gpt-4.1`, `o4-mini`.
  - Parse `usage.prompt_tokens`, `usage.completion_tokens`, `usage.prompt_tokens_details.cached_tokens`, and `usage.completion_tokens_details.reasoning_tokens`.
- **Mode B — Local Codex CLI Bridge (Desktop Linux/macOS optional auth mode)**:
  - If `auth_mode == "codex_cli"`, invoke local `codex exec --json` subprocess on Linux/macOS so users authenticated via ChatGPT Plus/Pro OAuth can run without a separate API key, parsing JSONL events and token usage from stdout.

### Provider 2: Claude Code / Anthropic (`claude_code.rs`)
- **Mode A — Direct Anthropic Messages API (`ANTHROPIC_API_KEY`)**:
  - Endpoint: `https://api.anthropic.com/v1/messages` with headers `x-api-key`, `anthropic-version: 2023-06-01`, `anthropic-beta: prompt-caching-2024-07-31`.
  - Default models: `claude-sonnet-4-6`, `claude-opus-4-6`, `claude-haiku-4-5`.
  - Automatically attach `cache_control: {"type": "ephemeral"}` on the system prompt and tool definitions to minimize multi-turn agent input token costs.
  - Parse `usage.input_tokens`, `usage.output_tokens`, `usage.cache_read_input_tokens`, `usage.cache_creation_input_tokens`.
- **Mode B — Local Claude Code CLI Bridge (Desktop Linux/macOS optional auth mode)**:
  - If `auth_mode == "claude_cli"`, invoke `claude -p --output-format json` subprocess on Linux/macOS for users logged into Claude Code CLI, parsing `total_cost_usd` and `usage` fields directly from Claude Code's JSON envelope.

### Provider 3: Agnes AI (`agnes_ai.rs`)
- **Endpoint**: `https://apihub.agnes-ai.com/v1/chat/completions` (configurable base URL for global/CN endpoints) with `Authorization: Bearer <AGNES_API_KEY>`.
- **Supported Models**: `agnes-2.5-pro-alpha`, `agnes-2.5-pro-theta`, `agnes-3.0-flash`, `agnes-2.5-flash` (including `:think` and `:fast` model suffixes for explicit reasoning toggle).
- **Compatibility**: OpenAI-compatible `messages`, `tools`, `tool_choice`, and `stream: true` (`stream_options: {"include_usage": true}`).
- **Token Parsing**: Extract `usage.prompt_tokens`, `usage.completion_tokens`, and `usage.prompt_tokens_details.cached_tokens` (reported by Agnes prompt cache).

### Provider 4: OpenRouter (`openrouter.rs`)
- **Endpoint**: `https://openrouter.ai/api/v1/chat/completions` with `Authorization: Bearer <OPENROUTER_API_KEY>`, `HTTP-Referer: https://github.com/xlsxrefine-ai`, and `X-Title: XlsxRefine-AI`.
- **Dynamic Model & Pricing Sync**:
  - Fetch `GET https://openrouter.ai/api/v1/models` and cache model IDs, context lengths, and exact `pricing.prompt` / `pricing.completion` rates into SQLite `model_pricing_cache`.
- **Token & Exact Cost Parsing**:
  - Enable `usage: {"include": true}` in OpenRouter requests so the response includes exact `usage.prompt_tokens`, `usage.completion_tokens`, `usage.prompt_tokens_details.cached_tokens`, and OpenRouter's authoritative `usage.cost` (USD).

---

## 7. CORE SPECIFICATION D: TOKEN USAGE & COST ANALYZER (`core/src/analytics/`)

Build a real, persistent analytics engine stored in SQLite (`xlsxrefine_analytics.db`):

### 7.1 SQLite Schema (`db.rs`)
```sql
CREATE TABLE IF NOT EXISTS usage_ledger (
    id TEXT PRIMARY KEY,
    timestamp_utc TEXT NOT NULL,
    session_id TEXT NOT NULL,
    platform TEXT NOT NULL,           -- 'cli-linux' | 'cli-macos' | 'android-apk'
    provider TEXT NOT NULL,           -- 'openai_codex' | 'claude_code' | 'agnes_ai' | 'openrouter'
    model_id TEXT NOT NULL,
    stage TEXT NOT NULL,              -- 'profile_reasoning' | 'tool_loop' | 'plan_review' | 'chat'
    prompt_tokens INTEGER NOT NULL,
    cached_tokens INTEGER NOT NULL DEFAULT 0,
    completion_tokens INTEGER NOT NULL DEFAULT 0,
    reasoning_tokens INTEGER NOT NULL DEFAULT 0,
    total_tokens INTEGER NOT NULL,
    estimated_cost_usd REAL NOT NULL,
    latency_ms INTEGER NOT NULL,
    workbook_name TEXT,
    rows_processed INTEGER DEFAULT 0
);

CREATE TABLE IF NOT EXISTS model_pricing_cache (
    provider TEXT NOT NULL,
    model_id TEXT NOT NULL,
    input_usd_per_1m REAL NOT NULL,
    cached_input_usd_per_1m REAL NOT NULL,
    output_usd_per_1m REAL NOT NULL,
    updated_at_utc TEXT NOT NULL,
    PRIMARY KEY (provider, model_id)
);
```

### 7.2 Analytics Capabilities (`reporter.rs`)
- **Real-Time Session HUD**: Track cumulative tokens & cost live during every agent turn.
- **Historical Aggregations**:
  - Breakdown by Provider (`openai_codex`, `claude_code`, `agnes_ai`, `openrouter`), by Model, by Date (`daily` / `weekly` / `monthly`), and by Workbook.
  - **Efficiency KPIs**:
    - *Cache Hit Ratio (%)* = `cached_tokens / (prompt_tokens + cached_tokens) * 100`
    - *Token Efficiency* = `total_tokens / max(rows_processed, 1) * 1000` (Tokens per 1,000 Excel rows cleaned)
    - *Cost Currency Display*: USD (`$0.0042`) + configurable IDR conversion (`Rp 68`).
- **Export**: Export full usage history to `.csv` or `.json`.

---

## 8. PLATFORM TARGET A: LINUX & MACOS CLI (`cli/`)

Build the `xlsxrefine` binary with `clap`:

### Commands & Flags
1. `xlsxrefine inspect <FILE.xlsx> [--json]`
   - Prints sheet overview, detected header rows, column data types, and a color-coded anomaly table.
2. `xlsxrefine clean <INPUT.xlsx> [-o <OUTPUT.xlsx>] [--provider <codex|claude|agnes|openrouter>] [--model <ID>] [--prompt "<custom instruction>"] [--yes] [--dry-run]`
   - Runs the AI Agent to inspect and clean the Excel file.
   - Displays a terminal **Cell Diff Preview Table** + **Estimated Token & Cost Summary** before writing `<OUTPUT.xlsx>` (unless `--yes` is passed).
   - Prints a final **Token Usage Receipt** at completion (Prompt, Cached, Reasoning, Output, Total Tokens, Latency, Cost in USD/IDR).
3. `xlsxrefine chat <FILE.xlsx> [--provider ...] [--model ...]`
   - Interactive REPL where the user can iteratively ask questions about the Excel file or give step-by-step cleanup instructions (e.g., *"Pisahkan kolom alamat jadi Kota dan Provinsi, lalu rapikan format tanggal ke DD/MM/YYYY"*), preview diffs, and undo/save.
4. `xlsxrefine usage [--period <today|7d|30d|all>] [--provider <NAME>] [--export-csv <FILE.csv>]`
   - Displays total tokens, cost breakdown, cache savings, tokens/1k rows, and terminal ASCII horizontal bar charts per provider and model.
5. `xlsxrefine config set --provider <NAME> --api-key <KEY> [--model <DEFAULT_MODEL>] [--auth-mode <api_key|codex_cli|claude_cli>] [--usd-idr-rate <RATE>]`
   - Stores configuration securely in `~/.config/xlsxrefine/config.toml` (with `0600` file permissions on Unix).

### Cross-Platform Build (`scripts/build-cli.sh`)
- Support building release targets:
  - Linux: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`
  - macOS: `x86_64-apple-darwin`, `aarch64-apple-darwin` (plus `lipo` universal binary helper when run on macOS).

---

## 9. PLATFORM TARGET B: ANDROID APK — KOTLIN & JETPACK COMPOSE (`android/`)

### 9.1 Native FFI Bridge (`scripts/build-android-libs.sh` & `NativeBridge.kt`)
- Export clean UniFFI interface (`core/src/xlsxrefine.udl` or proc-macros `#[derive(uniffi::Object)]`, `#[uniffi::export]`):
  - `inspect_workbook(path: String) -> Result<String, XlsxRefineError>` (JSON `WorkbookProfile`)
  - `run_agent_clean(path: String, output_path: String, instruction: String, provider_config_json: String, dry_run: Boolean, callback: Box<dyn AgentProgressCallback>) -> Result<String, XlsxRefineError>`
  - `get_usage_report(period: String, provider_filter: Option<String>) -> Result<String, XlsxRefineError>`
  - `sync_openrouter_models(api_key: String) -> Result<String, XlsxRefineError>`
- Compile `.so` libraries via `cargo ndk -t arm64-v8a -t x86_64 -o android/app/src/main/jniLibs build --release` and generate Kotlin bindings into `android/app/src/main/java/uniffi/xlsxrefine_core/`.

### 9.2 Jetpack Compose UI Screens (Material 3)
1. **HomeScreen**:
   - Material 3 TopAppBar with active Provider/Model pill badge and quick Token Spend counter.
   - Primary CTA card using `ActivityResultContracts.OpenDocument` (MIME `application/vnd.openxmlformats-officedocument.spreadsheetml.sheet`) to copy selected `.xlsx` into `context.cacheDir` for native Rust processing.
   - List of recently inspected/cleaned workbooks with one-tap Share (`FileProvider`) or Export (`CreateDocument`).
2. **InspectorScreen**:
   - Horizontal `ScrollableTabRow` per worksheet.
   - Health Score badge, detected header row indicator, merged cell warnings, and expandable Column Schema cards showing data types, null counts, and detected anomalies.
3. **AgentChatScreen & Diff Modal**:
   - Chat interface with quick-action chips (*"Rapikan Otomatis Semua"*, *"Standarisasi Tanggal & Rupiah"*, *"Hapus Duplikat & Baris Kosong"*, *"Unmerge & Rapikan Header"*).
   - Live step-by-step tool execution timeline (`Inspecting Schema` → `Checking Column Stats` → `Generating Plan` → `Dry-Run Preview`).
   - Interactive **Before vs After Diff BottomSheet** with cell-level highlights and **Apply & Export** button.
4. **SheetPreviewScreen**:
   - Synchronized 2D scrollable spreadsheet grid (`LazyColumn` + horizontal scroll state) displaying actual cells, formulas, and color-coded diff indicators (Modified = Amber, Cleaned/Standardized = Emerald, Removed = Rose).
5. **TokenAnalyticsScreen**:
   - Summary KPI cards: Total Tokens, Total Cost (USD & IDR), Cache Hit Rate (%), Avg Tokens / 1,000 Rows.
   - Custom Jetpack Compose `Canvas` stacked bar chart breaking down **Prompt**, **Cached**, **Reasoning**, and **Completion** tokens by provider (`Codex`, `Claude`, `Agnes AI`, `OpenRouter`).
   - Scrollable session history list with per-request token & latency details.
6. **SettingsScreen**:
   - Provider selector tabs for **OpenAI Codex**, **Claude Code**, **Agnes AI**, and **OpenRouter**.
   - Secure API key inputs stored via `EncryptedSharedPreferences` (Android Keystore).
   - Model dropdown (including Agnes `:think` / `:fast` toggle and OpenRouter live model search), max token budget slider, and USD→IDR rate input.

---

## 10. EXECUTION PLAN & VERIFICATION GATES

Execute implementation sequentially and pass each verification gate before proceeding:

- **Milestone 1 — Rust Core Excel Engine**:
  - Implement `core/src/excel/` (`profiler.rs`, `operations.rs`, `executor.rs`, `formatter.rs`).
  - Write unit & integration tests generating messy `.xlsx` fixtures (merged headers, Indonesian dates, `"Rp 1.250.000"` text-numbers, leading-zero NIKs, duplicate rows, `=SUM` formulas) and verifying deterministic cleanup + diff accuracy.
  - **Gate**: `cargo test -p xlsxrefine-core excel` passes 100%.
- **Milestone 2 — Multi-Provider LLM Layer, Agent Loop & SQLite Token Analytics**:
  - Implement `providers/` (`openai_codex.rs`, `claude_code.rs`, `agnes_ai.rs`, `openrouter.rs`), `agent/`, and `analytics/`.
  - Write unit tests verifying request serialization, streaming chunk parsing, tool-call roundtrips, and SQLite token/cost ledger calculations for all 4 providers.
  - **Gate**: `cargo test -p xlsxrefine-core` passes 100%.
- **Milestone 3 — Native CLI (Linux & macOS)**:
  - Implement `cli/` with `inspect`, `clean`, `chat`, `usage`, and `config` commands.
  - **Gate**: `cargo build --release -p xlsxrefine-cli` succeeds cleanly and CLI help/inspect/usage commands execute with zero errors.
- **Milestone 4 — UniFFI Bindings & Android Jetpack Compose APK**:
  - Implement UniFFI exports in `core/src/lib.rs`, run `scripts/build-android-libs.sh`, and implement all Kotlin/Jetpack Compose screens, ViewModels, and `SecureKeyStore`.
  - **Gate**: `./gradlew assembleDebug` in `android/` compiles cleanly and produces `app-debug.apk` with bundled native `.so` libraries.