<p align="center">
  <img src="docs/assets/banner.png" alt="XlsxRefine AI — clean messy Excel files with a reviewable AI plan" width="100%">
</p>

<h1 align="center">XlsxRefine AI</h1>

<p align="center">
  <strong>Clean, restructure, and format messy Excel workbooks with an AI agent you can review before anything changes.</strong>
</p>

<p align="center">
  <a href="https://github.com/XbibzOfficial777/xlsx-tool/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/XbibzOfficial777/xlsx-tool/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-green.svg"></a>
  <img alt="Rust" src="https://img.shields.io/badge/Rust-core-orange.svg">
  <img alt="Android" src="https://img.shields.io/badge/Android-Kotlin%20%2B%20Compose-3DDC84.svg">
  <a href="https://github.com/XbibzOfficial777/xlsx-tool/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/XbibzOfficial777/xlsx-tool?style=social"></a>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#features">Features</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#android-app">Android</a> ·
  <a href="README.id.md">Bahasa Indonesia</a>
</p>

---

Most spreadsheet cleaners ask an LLM to rewrite your table as text. That is how formulas break, styles disappear, leading zeros vanish, and large files overflow the context window.

**XlsxRefine AI takes a safer route.** A shared Rust core profiles the workbook, an AI agent proposes a typed, deterministic transformation plan, you review a dry-run cell diff, and only then does the engine apply the plan — with an automatic backup first.

## Features

- **Deep workbook profiler** — detects title banners, multi-row and merged headers, data ranges, footer totals, merged cells, column types, duplicates, empty rows/columns, and formula errors.
- **Semantic type detection** — integers, decimals, currency, dates (including Indonesian month names), phone numbers, national IDs and codes with leading zeros, email, boolean, formula, and free text.
- **Reviewable AI plans** — the agent emits typed operations instead of rewriting your data. Every plan can be previewed as a concrete cell-by-cell diff before it is committed.
- **Deterministic cleanup operations** — unmerge cells, normalize headers, drop empty rows/columns, clean text, standardize dates and numbers, preserve IDs as text, fill missing values, deduplicate rows, fix formulas, and restyle tables with freeze panes and AutoFilter.
- **Formula and identifier protection** — plans are validated before execution, formulas are tracked when rows shift, and identifier columns can be forced to text format so `0812…` and `00124` survive.
- **Four AI providers** — OpenAI/Codex, Anthropic Claude, Agnes AI, and OpenRouter, including optional local Codex/Claude CLI bridge modes on desktop.
- **Token and cost analytics** — every provider response is recorded in a local SQLite ledger with prompt, cached, reasoning, and completion tokens, estimated USD cost, and IDR conversion.
- **One core, two front ends** — a native CLI for Linux/macOS and an Android app (Kotlin + Jetpack Compose) bound to the same Rust core through UniFFI.
- **Local-first inspection** — `inspect` runs entirely offline with no API key. Workbook data is only sent to a provider when you run an AI command.

## Quick start

### Inspect a workbook (no API key needed)

Build from source with Rust 1.85 or newer:

```bash
git clone https://github.com/XbibzOfficial777/xlsx-tool.git
cd xlsx-tool
cargo run --release -p xlsxrefine-cli -- inspect path/to/workbook.xlsx
```

Add `--json` for machine-readable output:

```bash
cargo run --release -p xlsxrefine-cli -- inspect path/to/workbook.xlsx --json
```

Try it on the bundled messy sample workbook:

```bash
cargo run --release -p xlsxrefine-cli -- inspect examples/messy-sales.xlsx
```

```text
"Penjualan" · 9 rows × 6 columns · header row 3
| Issue                     | Count | Examples              |
| FormulaErrors             | 1     | ["F7"]                |
| LeadingZeroRisk           | 4     | ["C4","C5","C6","C7"] |
| MixedDateFormats          | 1     | ["A"]                 |
| NumbersStoredAsText       | 3     | ["E4","E6","E7"]      |
```

More synthetic samples live in [`examples/`](examples/README.md), covering merged
multi-row headers, mixed Indonesian/ISO dates, currency stored as text,
duplicate business keys, and formula errors with footer totals:

| Workbook | What it exercises |
| --- | --- |
| [`merged-sales-report.xlsx`](examples/merged-sales-report.xlsx) | Two-level merged headers, mixed dates, `Rp` text values, duplicate rows, error cells, footer total |
| [`inventory-keys.xlsx`](examples/inventory-keys.xlsx) | Leading-zero SKUs, duplicate business keys, inconsistent casing |
| [`attendance-dates.xlsx`](examples/attendance-dates.xlsx) | Indonesian and ISO dates in one column, NIK identifiers, error cell, footer total |

Each file is synthetic and safe to commit. The expected inspect highlights are
documented in [`examples/README.md`](examples/README.md) and enforced by tests.

### Clean a workbook with AI

Configure a provider once (stored in `~/.config/xlsxrefine/config.toml` with `0600` permissions), or use an environment variable:

```bash
export OPENROUTER_API_KEY="your-key"
# or: OPENAI_API_KEY, ANTHROPIC_API_KEY, AGNES_API_KEY

cargo run --release -p xlsxrefine-cli -- clean path/to/workbook.xlsx \
  --provider openrouter \
  --prompt "Standardize dates, remove duplicate rows, and format the header. Protect formulas and IDs."
```

Preview without writing anything:

```bash
cargo run --release -p xlsxrefine-cli -- clean path/to/workbook.xlsx --dry-run
```

Useful flags:

| Flag | Meaning |
| --- | --- |
| `--provider` | `codex`, `claude`, `agnes`, or `openrouter` |
| `--model` | Override the provider's default model |
| `--output` | Output path (default: `<name>.cleaned.xlsx`) |
| `--dry-run` | Show the diff, write nothing |
| `--yes` | Apply without the confirmation prompt |

### Chat with a workbook

```bash
cargo run --release -p xlsxrefine-cli -- chat path/to/workbook.xlsx
```

### Token and cost usage

```bash
cargo run --release -p xlsxrefine-cli -- usage --period all
cargo run --release -p xlsxrefine-cli -- usage --export-csv usage.csv
```

### Install the CLI binary

```bash
./scripts/build-cli.sh
# binary: target/release/xlsxrefine
```

## How it works

```mermaid
flowchart LR
    A[Workbook .xlsx] --> B[Rust profiler]
    B --> C[Workbook profile<br/>structure · types · anomalies]
    C --> D[AI agent<br/>structured tools]
    D --> E[TransformPlan<br/>typed operations]
    E --> F[Dry-run diff]
    F -->|you approve| G[Deterministic executor]
    F -->|you reject| H[Nothing changes]
    G --> I[Backup .bak.xlsx]
    G --> J[Cleaned workbook]
```

The agent never rewrites the table as raw text. It inspects metadata and bounded slices through structured tools, then proposes operations such as `StandardizeDateColumn` or `DeduplicateRows`. The Rust executor validates and applies them, so the result is reproducible and auditable.

## Android app

The Android app shares the exact same Rust core through UniFFI:

- Home screen with document picker and recent files
- Inspector with sheet tabs, schema health, and anomaly badges
- Agent chat with tool trace and diff review
- Before/after sheet preview
- Token analytics and provider settings with encrypted key storage

Build the native libraries, then the app:

```bash
# requires: Rust, cargo-ndk, Android NDK 27
cargo install cargo-ndk
./scripts/build-android-libs.sh
cd android && ./gradlew assembleDebug
```

Native `.so` libraries are generated by the script and intentionally not committed to git.

## Project layout

```text
xlsx-tool/
├── core/       # Shared Rust engine: profiler, executor, agent, providers, analytics
├── cli/        # Native CLI (xlsxrefine)
├── android/    # Kotlin + Jetpack Compose app (UniFFI bindings)
├── scripts/    # CLI and Android native build scripts
└── docs/       # Assets and documentation
```

## Safety and privacy

- `inspect` is fully offline.
- AI commands send workbook metadata and bounded cell slices to the provider **you** configure. Review your provider's data policy before using confidential files.
- Every commit creates a timestamped `.bak` backup unless you disable it in code/config.
- API keys are stored locally with restricted file permissions on desktop and encrypted storage on Android. Never commit a real key — `.env` files are git-ignored.

## Roadmap

- [ ] Prebuilt CLI binaries for Linux, macOS, and Windows on every release
- [ ] Signed Android APK/AAB releases
- [ ] More sample workbooks and before/after demos
- [ ] Additional providers and local-model support
- [ ] Spreadsheet diff export as HTML

Have an idea? Open a [feature request](https://github.com/XbibzOfficial777/xlsx-tool/issues/new?template=feature_request.yml) or start a [discussion](https://github.com/XbibzOfficial777/xlsx-tool/discussions).

## Contributing

Contributions are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md), run the test suite, and keep the shared-core rule: business logic belongs in `core/`, front ends stay thin.

```bash
cargo test --workspace
cargo clippy --workspace --all-targets
```

If XlsxRefine AI saves you time, a ⭐ helps other people find it.

## License

[MIT](LICENSE) © 2026 Xbibz Official

## Author

Built by **Xbibz Official** ([@XbibzOfficial777](https://github.com/XbibzOfficial777)) — Xbibz Technology ID.
