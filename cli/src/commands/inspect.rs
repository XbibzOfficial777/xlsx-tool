use comfy_table::{Cell, Color, Table};
use std::path::Path;
use xlsxrefine_core::{error::Result, excel};
pub fn show(path: &Path, json: bool) -> Result<()> {
    let p = excel::inspect(path)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&p)?);
        return Ok(());
    }
    println!(
        "{} · {} sheets · {} bytes",
        path.display(),
        p["sheet_count"],
        p["file_size"]
    );
    for s in p["sheets"].as_array().unwrap() {
        println!(
            "\n{} · {} rows × {} columns · header row {}",
            s["name"], s["rows"], s["columns_used"], s["header_row"]
        );
        let mut t = Table::new();
        t.set_header(["Column", "Header", "Type", "Empty", "Duplicates"]);
        for c in s["columns"].as_array().unwrap() {
            t.add_row(
                [
                    "column",
                    "header",
                    "semantic_type",
                    "null_count",
                    "duplicate_count",
                ]
                .map(|k| {
                    c[k].as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| c[k].to_string())
                }),
            );
        }
        println!("{t}");
        let mut t = Table::new();
        t.set_header(["Issue", "Count", "Examples"]);
        for (k, v) in s["issues"].as_object().unwrap() {
            t.add_row([
                Cell::new(k).fg(Color::Yellow),
                Cell::new(&v[0]),
                Cell::new(&v[1]),
            ]);
        }
        println!("{t}");
    }
    Ok(())
}
