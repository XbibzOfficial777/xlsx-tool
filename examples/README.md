# Sample workbooks

Every workbook in this directory is small synthetic data created for demos and
tests. None of it comes from real users, customers, or confidential files.

Inspect any sample locally without an API key:

```bash
cargo run --release -p xlsxrefine-cli -- inspect examples/merged-sales-report.xlsx
```

Add `--json` for the full machine-readable profile.

## What each sample exercises

| Workbook | Shape | Expected `inspect` highlights |
| --- | --- | --- |
| `messy-sales.xlsx` | 9 rows x 6 columns, header row 3 | `FormulaErrors` at `F7`, `LeadingZeroRisk` at `C4:C7`, `MixedDateFormats` at `A`, `NumbersStoredAsText` at `E4`, `E6`, `E7` |
| `merged-sales-report.xlsx` | 11 rows x 8 columns, header rows 3 and 4, footer row 11 | `MergedHeaderCells` at `D3:E3`, `MixedDateFormats` at `B`, `NumbersStoredAsText` at `F5:F10`, `DuplicateRows` at row 8, `FormulaErrors` at `H7` and `H8`, `InconsistentCasing` at `C`, `LeadingTrailingWhitespace` at `C5` |
| `inventory-keys.xlsx` | 10 rows x 5 columns, header row 3, footer row 10 | `DuplicateRows` at row 6, `LeadingZeroRisk` at `A4:A9`, `InconsistentCasing` at `B` |
| `attendance-dates.xlsx` | 10 rows x 6 columns, header row 3, footer row 10 | `MixedDateFormats` at `C` and `D`, `FormulaErrors` at `F7`, `LeadingZeroRisk` at `A4:A9`, `InconsistentCasing` at `F` |

The synthetic scenarios cover:

- title banners and a merged two-level header (`Periode` spanning `Mulai` and `Selesai`)
- mixed ISO, `DD/MM/YYYY`, and Indonesian month names in the same column
- currency values such as `Rp 1.250.000` stored as text instead of numbers
- duplicate business keys and one exact duplicate row
- formula error values (`#N/A`, `#VALUE!`) and a `Grand Total` footer

`cargo test -p xlsxrefine-core --test excel examples_cover_expected_inspect_highlights`
keeps these expectations in sync with the profiler.
