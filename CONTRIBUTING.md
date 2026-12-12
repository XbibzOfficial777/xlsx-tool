# Contributing to XlsxRefine AI

Thanks for helping make spreadsheet cleanup safer and smarter.

## Ground rules

1. **Shared core first.** Business logic, spreadsheet handling, provider adapters, and analytics belong in `core/`. The CLI and Android app stay thin.
2. **Deterministic execution.** The AI proposes typed operations; it never rewrites workbook data as raw text.
3. **No secrets in git.** Never commit API keys, `.env` files, keystores, or real user workbooks. Use small synthetic fixtures in tests.
4. **Backwards-compatible plans.** `TransformOp` is serialized; adding variants is fine, renaming or removing them needs a migration note.

## Development setup

```bash
git clone https://github.com/XbibzOfficial777/xlsx-tool.git
cd xlsx-tool
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --all
```

Android work additionally needs Android SDK 35, NDK 27, and `cargo-ndk`:

```bash
cargo install cargo-ndk
./scripts/build-android-libs.sh
cd android && ./gradlew assembleDebug
```

## Pull requests

- Keep each PR focused on one change.
- Add or update tests for behavior changes, especially profiler, executor, and provider request shapes.
- Update `README.md` and `README.id.md` when user-facing behavior changes.
- Describe how you tested, and attach before/after examples for spreadsheet changes when possible.

## Reporting bugs

Use the bug report template and include a minimal synthetic workbook if you can. Never attach confidential spreadsheets or API keys.
