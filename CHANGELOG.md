# Changelog

All notable changes to XlsxRefine AI are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Additional synthetic example workbooks for merged multi-row headers, mixed Indonesian/ISO dates, currency stored as text, duplicate business keys, and formula errors with footer totals, plus documented expected `inspect` highlights and regression tests.

## [0.1.0] - 2026-12-12

### Added

- Shared Rust core with deep workbook profiler and anomaly detection.
- Deterministic transformation engine with dry-run cell diffs and automatic backups.
- AI agent with structured tools and typed transformation plans.
- Providers: OpenAI/Codex, Anthropic Claude, Agnes AI, and OpenRouter.
- SQLite token and cost analytics with IDR conversion.
- Native CLI: `inspect`, `clean`, `chat`, `usage`, and `config`.
- Android app (Kotlin + Jetpack Compose) bound to the Rust core via UniFFI.
