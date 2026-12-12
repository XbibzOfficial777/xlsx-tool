use comfy_table::{Cell, Table};
use serde_json::Value;
pub fn show(v: &Value) {
    let d = &v["diff"];
    let mut t = Table::new();
    t.set_header([
        "Sheet",
        "Cell",
        "Before",
        "After",
        "Old format",
        "New format",
    ]);
    if let Some(rows) = d["samples"].as_array() {
        for r in rows {
            t.add_row(
                [
                    "sheet",
                    "coord",
                    "old_value",
                    "new_value",
                    "old_format",
                    "new_format",
                ]
                .map(|k| Cell::new(r[k].as_str().unwrap_or(""))),
            );
        }
    }
    for warning in d["warnings"].as_array().into_iter().flatten() {
        if let Some(text) = warning.as_str() {
            eprintln!("{text}");
        }
    }
    println!(
        "{t}\n{} changed cells · {} rows removed",
        d["cells_modified"], d["rows_removed"]
    );
}
