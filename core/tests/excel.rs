use serde_json::json;
use umya_spreadsheet::{reader, writer};
use xlsxrefine_core::excel::*;
#[test]
fn excel_clean_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("messy.xlsx");
    let mut book = umya_spreadsheet::new_file();
    let s = book.get_sheet_mut(&0).unwrap();
    s.get_cell_mut("A1").set_value_string("LAPORAN PENJUALAN");
    s.add_merge_cells("A1:E1");
    for (i, h) in ["NIK", "Tanggal", "Harga", "Nama", "Formula"]
        .iter()
        .enumerate()
    {
        s.get_cell_mut((i as u32 + 1, 3)).set_value_string(*h);
    }
    for r in 4..=5 {
        for (i, v) in ["00124", "12 Agustus 2026", "Rp 1.250.000", "  Ani  "]
            .iter()
            .enumerate()
        {
            s.get_cell_mut((i as u32 + 1, r)).set_value_string(*v);
        }
        s.get_cell_mut((5, r)).set_formula("SUM(C4)");
    }
    writer::xlsx::write(&book, &file).unwrap();
    let old = std::fs::read(&file).unwrap();
    let p = inspect(&file).unwrap();
    assert_eq!(p["sheets"][0]["header_row"], 3);
    assert_eq!(p["sheets"][0]["issues"]["DuplicateRows"][0], 1);
    let plan=serde_json::from_value(json!({"summary":"Normalize sales table","operations":[
 {"op":"PreserveAsTextColumn","sheet":"Sheet1","column":"A"},
 {"op":"StandardizeDateColumn","sheet":"Sheet1","column":"B","input_hints":[],"excel_number_format":"dd/mm/yyyy"},
 {"op":"StandardizeNumericColumn","sheet":"Sheet1","column":"C","strip_currency_symbols":true,"decimal_separator":",","thousand_separator":".","excel_number_format":"#,##0"},
 {"op":"CleanTextColumn","sheet":"Sheet1","column":"D","trim":true,"collapse_spaces":true,"remove_non_printable":true},
 {"op":"DeduplicateRows","sheet":"Sheet1","key_columns":["A"],"keep":"First"}]})).unwrap();
    let (next, diff) = preview(&reader::xlsx::read(&file).unwrap(), &plan).unwrap();
    assert_eq!(old, std::fs::read(&file).unwrap());
    assert_eq!(diff.rows_removed, 1);
    assert!(diff
        .samples
        .iter()
        .any(|d| d.coord == "C4" && d.new_value == "1250000"));
    save(&next, &file, &file, true).unwrap();
    let done = reader::xlsx::read(&file).unwrap();
    let s = done.get_sheet(&0).unwrap();
    assert_eq!(s.get_value("A4"), "00124");
    assert_eq!(s.get_value("D4"), "Ani");
    assert_eq!(s.get_cell("B4").unwrap().get_value_number(), Some(46246.));
    assert_eq!(s.get_cell("E4").unwrap().get_formula(), "SUM(C4)");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
}
#[test]
fn excel_refuses_invalid_plan() {
    let book = umya_spreadsheet::new_file();
    let plan = TransformPlan {
        summary: "test".into(),
        operations: vec![TransformOp::FixOrInsertFormula {
            sheet: "Sheet1".into(),
            cell_or_range: "A0".into(),
            formula: "=1".into(),
        }],
    };
    assert!(preview(&book, &plan).is_err());
}

#[test]
fn excel_agent_slice_and_plan_dispatch() {
    use xlsxrefine_core::agent::tools::Session;
    let mut book = umya_spreadsheet::new_file();
    let sheet = book.get_sheet_mut(&0).unwrap();
    sheet.get_cell_mut("A1").set_value_string("Email");
    for row in 2..=64 {
        sheet
            .get_cell_mut((1, row))
            .set_value_string("x@example.com");
    }
    let mut session = Session {
        book,
        pending: None,
        size: 0,
    };
    let rows = session
        .query(
            "read_sheet_slice",
            &json!({"sheet":"Sheet1","start_row":1,"end_row":99}),
        )
        .unwrap();
    assert_eq!(rows.as_array().unwrap().len(), 60);
    let stats = session
        .query(
            "analyze_column_values",
            &json!({"sheet":"Sheet1","column":"A","top_n":3}),
        )
        .unwrap();
    assert_eq!(stats["frequency"][0][1], 63);
    let preview=session.query("preview_transform_plan",&json!({"summary":"Keep first email","operations":[{"op":"DeduplicateRows","sheet":"Sheet1","key_columns":["A"],"keep":"First"}]})).unwrap();
    assert_eq!(preview["diff"]["rows_removed"], 62);
    assert_eq!(session.book.get_sheet(&0).unwrap().get_highest_row(), 64);
}

#[test]
fn excel_layout_fill_and_formulas_survive_save() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("layout.xlsx");
    let mut book = umya_spreadsheet::new_file();
    let s = book.get_sheet_mut(&0).unwrap();
    s.get_cell_mut("A1").set_value_string("Group");
    s.add_merge_cells("A1:B1");
    s.get_cell_mut("A2").set_value_string("Name");
    s.get_cell_mut("B2").set_value_string("Price");
    s.get_cell_mut("A3").set_value_string("Ana");
    s.get_cell_mut("B3").set_value_number(2);
    s.get_cell_mut("B4").set_value_number(3);
    let plan=serde_json::from_value(json!({"summary":"Format table","operations":[
 {"op":"UnmergeCells","sheet":"Sheet1","range":"A1:B1","fill_strategy":{"FlattenHeaderWithSeparator":" / "}},
 {"op":"DropRows","sheet":"Sheet1","rows":[1]},
 {"op":"NormalizeHeaders","sheet":"Sheet1","header_rows":[1],"target_row":1,"naming_style":"TitleCase"},
 {"op":"FillMissingValues","sheet":"Sheet1","column":"A","strategy":"ForwardFill"},
 {"op":"FixOrInsertFormula","sheet":"Sheet1","cell_or_range":"C3","formula":"=SUM(B2:B3)"},
 {"op":"StyleAndLayoutTable","sheet":"Sheet1","header_row":1,"table_end_row":3,"theme":"Blue","auto_fit_columns":true,"freeze_header":true,"enable_autofilter":true,"landscape_fit_page":true}
 ]})).unwrap();
    let (out, d) = preview(&book, &plan).unwrap();
    assert_eq!(d.formulas_added, 1);
    save(&out, &path, &path, false).unwrap();
    let book = reader::xlsx::read(&path).unwrap();
    let s = book.get_sheet(&0).unwrap();
    assert_eq!(s.get_value("A3"), "Ana");
    assert_eq!(s.get_value("A1"), "Group / Name");
    assert_eq!(s.get_cell("C3").unwrap().get_formula(), "SUM(B2:B3)");
    assert!(s.get_auto_filter().is_some());
    assert!(s.get_sheets_views().get_sheet_view_list()[0]
        .get_pane()
        .is_some());
}
#[test]
fn excel_preserves_inline_string_identifiers() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/inline-text.xlsx");
    let p = inspect(&path).unwrap();
    assert_eq!(p["sheets"][0]["columns"][0]["samples"][0], "00124");
    assert_eq!(p["sheets"][0]["columns"][0]["null_count"], 0);
}
#[test]
fn excel_multilevel_header_and_footer() {
    let mut book = umya_spreadsheet::new_file();
    let s = book.get_sheet_mut(&0).unwrap();
    for (at, v) in [
        ("A1", "LAPORAN"),
        ("A4", "NIK"),
        ("B4", "Periode"),
        ("B5", "Mulai"),
        ("C5", "Selesai"),
        ("A6", "00124"),
        ("B6", "12/08/2026"),
        ("C6", "20/08/2026"),
        ("A7", "Grand Total"),
    ] {
        s.get_cell_mut(at).set_value_string(v);
    }
    for m in ["A1:C1", "A4:A5", "B4:C4"] {
        s.add_merge_cells(m);
    }
    let p = xlsxrefine_core::excel::profiler::profile(&book, 0);
    let sheet = &p["sheets"][0];
    assert_eq!(sheet["header_rows"], json!([4, 5]));
    assert_eq!(sheet["columns"][0]["header"], "NIK");
    assert_eq!(sheet["columns"][2]["header"], "Periode Selesai");
    assert_eq!(sheet["data_end_row"], 6);
}

#[test]
fn excel_tracks_shifted_formulas_and_unparsed_values() {
    let mut book = umya_spreadsheet::new_file();
    let sheet = book.get_sheet_mut(&0).unwrap();
    sheet.get_cell_mut("A1").set_value_string("Amount");
    sheet.get_cell_mut("A2").set_value_string("draft");
    sheet.get_cell_mut("A3").set_value_string("unknown");
    sheet.get_cell_mut("B3").set_formula("SUM(A3)");
    let plan=serde_json::from_value(json!({"summary":"Remove draft","operations":[
        {"op":"DropRows","sheet":"Sheet1","rows":[2]},
        {"op":"StandardizeNumericColumn","sheet":"Sheet1","column":"A","strip_currency_symbols":true,"decimal_separator":",","thousand_separator":".","excel_number_format":"#,##0"}
    ]})).unwrap();
    let (_, diff) = preview(&book, &plan).unwrap();
    assert_eq!(diff.rows_removed, 1);
    assert_eq!(diff.formulas_preserved, 1);
    assert_eq!(diff.formulas_added, 0);
    assert_eq!(diff.warnings.len(), 1);
    let bad = TransformPlan {
        summary: "formula".into(),
        operations: vec![TransformOp::FixOrInsertFormula {
            sheet: "Sheet1".into(),
            cell_or_range: "C2".into(),
            formula: "=SUM(A2".into(),
        }],
    };
    assert!(preview(&book, &bad).is_err());
}

#[test]
fn examples_cover_expected_inspect_highlights() {
    fn sheet(path: &std::path::Path) -> serde_json::Value {
        let profile = inspect(path).unwrap();
        profile["sheets"][0].clone()
    }
    fn has_issue(sheet: &serde_json::Value, name: &str) -> bool {
        sheet["issues"].get(name).is_some()
    }
    let examples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples");

    let sales = sheet(&examples.join("merged-sales-report.xlsx"));
    assert_eq!(sales["header_rows"], json!([3, 4]));
    assert_eq!(sales["footer_start_row"], 11);
    let merged = sales["merged_ranges"].as_array().unwrap();
    for range in ["D3:E3", "A1:H1"] {
        assert!(
            merged.iter().any(|value| value.as_str() == Some(range)),
            "missing merged range {range}"
        );
    }
    for issue in [
        "MergedHeaderCells",
        "MixedDateFormats",
        "NumbersStoredAsText",
        "DuplicateRows",
        "FormulaErrors",
        "InconsistentCasing",
        "LeadingTrailingWhitespace",
    ] {
        assert!(has_issue(&sales, issue), "missing issue {issue}");
    }
    assert_eq!(sales["issues"]["MergedHeaderCells"][1][0], "D3:E3");
    assert_eq!(sales["issues"]["DuplicateRows"][1][0], "8");
    assert_eq!(sales["issues"]["FormulaErrors"][1], json!(["H7", "H8"]));
    assert_eq!(
        sales["issues"]["NumbersStoredAsText"][0],
        json!(6),
        "currency stored as text"
    );

    let inventory = sheet(&examples.join("inventory-keys.xlsx"));
    assert_eq!(inventory["columns"][0]["header"], "SKU");
    assert_eq!(inventory["header_row"], 3);
    assert_eq!(inventory["footer_start_row"], 10);
    for issue in ["DuplicateRows", "LeadingZeroRisk", "InconsistentCasing"] {
        assert!(has_issue(&inventory, issue), "missing issue {issue}");
    }
    assert_eq!(inventory["issues"]["LeadingZeroRisk"][0], json!(6));

    let attendance = sheet(&examples.join("attendance-dates.xlsx"));
    assert_eq!(attendance["header_row"], 3);
    assert_eq!(attendance["footer_start_row"], 10);
    for issue in [
        "MixedDateFormats",
        "FormulaErrors",
        "LeadingZeroRisk",
        "InconsistentCasing",
    ] {
        assert!(has_issue(&attendance, issue), "missing issue {issue}");
    }
    assert_eq!(
        attendance["issues"]["MixedDateFormats"][1],
        json!(["C", "D"])
    );
    assert_eq!(attendance["issues"]["FormulaErrors"][1][0], "F7");
}
