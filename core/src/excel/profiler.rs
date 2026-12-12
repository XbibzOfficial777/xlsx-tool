use crate::error::{invalid, Result};
use calamine::{open_workbook_auto, Reader};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use umya_spreadsheet::{Spreadsheet, Worksheet};
pub fn letter(mut n: u32) -> String {
    let mut s = String::new();
    while n > 0 {
        n -= 1;
        s.insert(0, (b'A' + (n % 26) as u8) as char);
        n /= 26
    }
    s
}
pub fn col(s: &str) -> Result<u32> {
    let mut n = 0;
    for b in s.bytes() {
        if !b.is_ascii_uppercase() || n > 16384 {
            return Err(invalid("Invalid column"));
        }
        n = n * 26 + u32::from(b - b'A' + 1)
    }
    if !(1..=16384).contains(&n) {
        return Err(invalid("Invalid column"));
    }
    Ok(n)
}
pub fn bounds(s: &Worksheet) -> (u32, u32) {
    let (w, h) = s.get_highest_column_and_row();
    let mut header = 1;
    let mut best = 0;
    for r in 1..=h.min(25) {
        let mut text = 0;
        let mut filled = 0;
        for c in 1..=w {
            if let Some(v) = s.get_cell((c, r)) {
                if !v.get_value().is_empty() {
                    filled += 1;
                    if v.get_data_type() == "s" {
                        text += 1
                    }
                }
            }
        }
        let score = if filled > 0 {
            (text + filled) * 2 + u32::from(text == filled)
        } else {
            0
        };
        if score > best {
            header = r;
            best = score
        }
        if filled >= w.max(2) && text == filled {
            break;
        }
    }
    // A merged group above several leaf labels identifies a two-level header.
    for merge in s.get_merge_cells() {
        let left = merge.get_coordinate_start_col().map_or(0, |v| *v.get_num());
        let right = merge.get_coordinate_end_col().map_or(0, |v| *v.get_num());
        let r = merge.get_coordinate_end_row().map_or(0, |v| *v.get_num());
        if left > 0
            && right > left
            && (left > 1 || right < w)
            && r > 0
            && r < 25
            && r < h
            && r <= header
        {
            let children = (left..=right)
                .filter(|c| {
                    s.get_cell((*c, r + 1)).is_some_and(|v| {
                        v.get_data_type() == "s"
                            && kind(&v.get_value(), "", v.is_formula()) == "FreeText"
                    })
                })
                .count();
            if children >= 2 {
                header = r + 1;
                break;
            }
        }
    }
    let footer = (header + 1..=h).find(|r| {
        (1..=w.min(3)).any(|c| {
            matches!(
                s.get_value((c, *r)).trim().to_lowercase().as_str(),
                "total" | "subtotal" | "grand total"
            )
        })
    });
    (header, footer.map(|r| r - 1).unwrap_or(h))
}
fn kind(v: &str, header: &str, formula: bool) -> &'static str {
    let h = header.to_lowercase();
    let s = v.trim();
    if formula {
        "Formula"
    } else if ["phone", "telp", "telepon", "hp"]
        .iter()
        .any(|k| h.contains(k))
    {
        "PhoneNumber"
    } else if ["nik", "sku", "invoice", "kode", "code", "id"].contains(&h.as_str())
        || (s.starts_with('0') && s.len() > 1 && s.bytes().all(|b| b.is_ascii_digit()))
    {
        "NationalIdOrCode"
    } else if s.starts_with("Rp") {
        "Currency(IDR)"
    } else if s.starts_with('$') {
        "Currency(USD)"
    } else if s.starts_with('€') {
        "Currency(EUR)"
    } else if super::operations::date(s, &[]).is_some() {
        if s.contains('-') {
            "Date(ISO)"
        } else if s.contains('/') {
            if s.split('/')
                .nth(1)
                .and_then(|x| x.parse::<u32>().ok())
                .unwrap_or(0)
                > 12
            {
                "Date(MDY)"
            } else {
                "Date(DMY)"
            }
        } else {
            "Date(IndoText)"
        }
    } else if s.parse::<i64>().is_ok() {
        "Integer"
    } else if s.parse::<f64>().is_ok() {
        "Decimal"
    } else if s.contains('@') && s.contains('.') {
        "Email"
    } else if ["true", "false"].contains(&s.to_lowercase().as_str()) {
        "Boolean"
    } else {
        "FreeText"
    }
}
pub fn profile(book: &Spreadsheet, size: u64) -> Value {
    let mut sheets = vec![];
    for s in book.get_sheet_collection() {
        let (w, h) = s.get_highest_column_and_row();
        let (header, end) = bounds(s);
        let merges: Vec<_> = s.get_merge_cells().iter().map(|m| m.get_range()).collect();
        let mut issues: BTreeMap<String, (usize, Vec<String>)> = BTreeMap::new();
        let mut issue = |name: &str, at: String| {
            let e = issues.entry(name.into()).or_default();
            e.0 += 1;
            if e.1.len() < 8 {
                e.1.push(at)
            }
        };
        let mut columns = vec![];
        let mut seen_rows = BTreeSet::new();
        for r in header + 1..=end {
            let vals: Vec<_> = (1..=w)
                .map(|c| {
                    s.get_cell((c, r))
                        .map(|v| {
                            if v.is_formula() {
                                format!("={}", v.get_formula())
                            } else {
                                v.get_value().into_owned()
                            }
                        })
                        .unwrap_or_default()
                })
                .collect();
            if vals.iter().all(String::is_empty) {
                issue("EmptyRowsOrColumns", r.to_string())
            } else if !seen_rows.insert(vals) {
                issue("DuplicateRows", r.to_string())
            }
        }
        for c in 1..=w {
            let l = letter(c);
            let mut name = s.get_value((c, header));
            for merge in s.get_merge_cells() {
                let left = merge
                    .get_coordinate_start_col()
                    .map(|v| *v.get_num())
                    .unwrap_or(0);
                let right = merge
                    .get_coordinate_end_col()
                    .map(|v| *v.get_num())
                    .unwrap_or(0);
                let row = merge
                    .get_coordinate_end_row()
                    .map(|v| *v.get_num())
                    .unwrap_or(0);
                let top = merge
                    .get_coordinate_start_row()
                    .map_or(row, |v| *v.get_num());
                if left == c && right == c && top < header && header <= row && name.is_empty() {
                    name = s.get_value((c, top));
                }
                if row + 1 == header && left <= c && c <= right && (left > 1 || right < w) {
                    let parent = s.get_value((left, row));
                    if !parent.is_empty() {
                        name = format!("{parent} {name}").trim().into();
                    }
                }
            }
            let mut unique = BTreeSet::new();
            let mut samples = vec![];
            let mut types = BTreeMap::new();
            let mut missing = 0;
            let mut cases = BTreeSet::new();
            let mut values_by_type = BTreeMap::new();
            let mut numeric = Vec::new();
            for r in header + 1..=end {
                let v = s.get_cell((c, r));
                let val = s.get_value((c, r));
                let formula = v.is_some_and(|x| x.is_formula());
                if val.is_empty() && !formula {
                    missing += 1;
                    continue;
                }
                let at = format!("{l}{r}");
                let format = v
                    .and_then(|cell| cell.get_style().get_number_format())
                    .map(|n| n.get_format_code())
                    .unwrap_or("");
                let k = if !formula
                    && v.is_some_and(|cell| cell.get_data_type() == "n")
                    && format.to_lowercase().contains("yy")
                {
                    "Date(Excel)"
                } else {
                    kind(&val, &name, formula)
                };
                *types.entry(k).or_insert(0u32) += 1;
                let examples = values_by_type.entry(k).or_insert_with(Vec::new);
                if examples.len() < 8 {
                    examples.push(json!({"coord":at,"value":val}));
                }
                if matches!(k, "Decimal" | "Integer") {
                    if let Ok(n) = val.trim().parse::<f64>() {
                        if n.is_finite() {
                            numeric.push((n, at.clone()));
                        }
                    }
                }
                if unique.insert(val.clone()) && samples.len() < 8 {
                    samples.push(val.clone())
                }
                if val.trim() != val {
                    issue("LeadingTrailingWhitespace", at.clone())
                }
                if val.contains('\u{a0}') {
                    issue("NonBreakingSpace", at.clone())
                }
                if val.contains("  ") {
                    issue("MultipleInternalSpaces", at.clone())
                }
                if k == "FreeText" && val.chars().any(char::is_alphabetic) {
                    cases.insert(if val == val.to_uppercase() {
                        0
                    } else if val == val.to_lowercase() {
                        1
                    } else {
                        2
                    });
                }
                if (["Integer", "Decimal"].contains(&k) || k.starts_with("Currency"))
                    && v.is_some_and(|x| x.get_data_type() == "s")
                {
                    issue("NumbersStoredAsText", at.clone())
                }
                if val.trim().starts_with('0') && matches!(k, "NationalIdOrCode" | "PhoneNumber") {
                    issue("LeadingZeroRisk", at.clone())
                }
                if ["#REF!", "#DIV/0!", "#VALUE!", "#NAME?", "#N/A"]
                    .iter()
                    .any(|err| {
                        val.contains(err) || v.is_some_and(|x| x.get_formula().contains(err))
                    })
                {
                    issue("FormulaErrors", at)
                }
            }
            if cases.len() > 1 {
                issue("InconsistentCasing", l.clone())
            }
            if types.keys().filter(|t| t.starts_with("Date")).count() > 1 {
                issue("MixedDateFormats", l.clone())
            }
            if unique.is_empty() {
                issue("EmptyRowsOrColumns", l.clone())
            }
            let typ = if types.len() == 1 {
                *types.keys().next().unwrap()
            } else {
                "Mixed"
            };
            let dominant = types.iter().max_by_key(|(_, n)| *n).map(|(t, _)| *t);
            let mismatches = values_by_type
                .into_iter()
                .filter(|(t, _)| Some(*t) != dominant)
                .flat_map(|(_, v)| v)
                .take(8)
                .collect::<Vec<_>>();
            let mut outliers = Vec::new();
            if numeric.len() >= 4 {
                numeric.sort_by(|a, b| a.0.total_cmp(&b.0));
                let q1 = numeric[(numeric.len() - 1) / 4].0;
                let q3 = numeric[(numeric.len() - 1) * 3 / 4].0;
                let spread = 1.5 * (q3 - q1);
                outliers = numeric
                    .iter()
                    .filter(|(v, _)| *v < q1 - spread || *v > q3 + spread)
                    .take(8)
                    .map(|(v, at)| json!({"coord":at,"value":v}))
                    .collect();
            }
            columns.push(json!({"column":l,"header":name.trim(),"semantic_type":typ,"types":types,"format_mismatch_examples":mismatches,"outliers":outliers,"samples":samples,"null_count":missing,"unique_count":unique.len(),"duplicate_count":end.saturating_sub(header) as usize-missing-unique.len()}));
        }
        for m in s.get_merge_cells() {
            if m.get_coordinate_end_row()
                .is_some_and(|x| *x.get_num() >= header.saturating_sub(1).max(1))
            {
                issue("MergedHeaderCells", m.get_range())
            }
        }
        let frozen = s
            .get_sheets_views()
            .get_sheet_view_list()
            .iter()
            .any(|v| v.get_pane().is_some());
        if !frozen
            || s.get_auto_filter().is_none()
            || s.get_column_dimensions().is_empty()
            || (1..=w).all(|c| {
                s.get_cell((c, header))
                    .and_then(|v| v.get_style().get_font())
                    .is_none()
            })
        {
            issue("UnformattedPresentation", format!("A{header}"))
        }
        let grouped = header > 1
            && s.get_merge_cells().iter().any(|m| {
                m.get_coordinate_end_row()
                    .is_some_and(|v| *v.get_num() == header - 1)
                    && (m.get_coordinate_end_col().is_some_and(|v| *v.get_num() < w)
                        || m.get_coordinate_start_col()
                            .is_some_and(|v| *v.get_num() > 1))
            });
        let first = if grouped { header - 1 } else { header };
        sheets.push(json!({"name":s.get_name(),"visibility":format!("{:?}",s.get_state()),"rows":h,"columns_used":w,"header_row":header,"header_rows":(first..=header).collect::<Vec<_>>(),"preamble_rows":(1..first).collect::<Vec<_>>(),"footer_start_row":(end<h).then_some(end+1),"data_start_row":header+1,"data_end_row":end,"merged_ranges":merges,"columns":columns,"issues":issues}));
    }
    json!({"file_size":size,"sheet_count":sheets.len(),"sheets":sheets})
}
/// Preserve text types for OOXML inline strings that the styling reader infers as numbers.
pub fn load_xlsx(path: &Path) -> Result<Spreadsheet> {
    let mut book = umya_spreadsheet::reader::xlsx::read(path).map_err(invalid)?;
    let mut raw: calamine::Xlsx<_> = calamine::open_workbook(path).map_err(invalid)?;
    for name in raw.sheet_names() {
        let range = raw.worksheet_range(&name).map_err(invalid)?;
        let (row, col) = range.start().unwrap_or_default();
        let sheet = book
            .get_sheet_by_name_mut(&name)
            .ok_or_else(|| invalid("Worksheet metadata mismatch"))?;
        for (r, c, v) in range.used_cells() {
            if let calamine::Data::String(text) = v {
                let pos = (col + c as u32 + 1, row + r as u32 + 1);
                if sheet.get_cell(pos).is_some_and(|v| {
                    !v.is_formula() && (v.get_data_type() != "s" || v.get_value().as_ref() != text)
                }) {
                    sheet.get_cell_mut(pos).set_value_string(text);
                }
            }
        }
    }
    Ok(book)
}
pub fn inspect(path: &Path) -> Result<Value> {
    let size = std::fs::metadata(path)?.len();
    if path
        .extension()
        .and_then(|x| x.to_str())
        .is_some_and(|x| x.eq_ignore_ascii_case("xlsx"))
    {
        return Ok(profile(&load_xlsx(path)?, size));
    }
    let mut source = open_workbook_auto(path).map_err(invalid)?;
    let mut book = umya_spreadsheet::new_file_empty_worksheet();
    for name in source.sheet_names() {
        let target = book.new_sheet(&name).map_err(invalid)?;
        let range = source.worksheet_range(&name).map_err(invalid)?;
        let (y, x) = range.start().unwrap_or_default();
        for (r, c, v) in range.used_cells() {
            use calamine::Data;
            let cell = target.get_cell_mut((c as u32 + x + 1, r as u32 + y + 1));
            match v {
                Data::String(text) | Data::DateTimeIso(text) | Data::DurationIso(text) => {
                    cell.set_value_string(text)
                }
                Data::Float(n) => cell.set_value_number(*n),
                Data::Int(n) => cell.set_value_number(*n as f64),
                Data::Bool(b) => cell.set_value_bool(*b),
                Data::Error(err) => cell.set_error(err.to_string()),
                Data::DateTime(date) => {
                    cell.set_value_number(date.as_f64());
                    cell.get_style_mut()
                        .get_number_format_mut()
                        .set_format_code("yyyy-mm-dd");
                    cell
                }
                Data::Empty => cell.set_blank(),
            };
        }
        let formulas = source.worksheet_formula(&name).map_err(invalid)?;
        let (y, x) = formulas.start().unwrap_or_default();
        for (r, c, v) in formulas.used_cells() {
            target
                .get_cell_mut((c as u32 + x + 1, r as u32 + y + 1))
                .set_formula(v);
        }
    }
    Ok(profile(&book, size))
}
