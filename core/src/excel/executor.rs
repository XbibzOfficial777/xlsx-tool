use super::{
    operations::*,
    profiler::{bounds, col, letter},
};
use crate::error::{invalid, Result};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use umya_spreadsheet::{Cell, Spreadsheet, Worksheet};
fn point(s: &str) -> Result<(u32, u32)> {
    let i = s
        .find(|c: char| c.is_ascii_digit())
        .ok_or_else(|| invalid("Expected A1 coordinate"))?;
    let c = col(&s[..i])?;
    let r = s[i..].parse::<u32>().map_err(invalid)?;
    if !(1..=1048576).contains(&r) {
        return Err(invalid("Invalid row"));
    }
    Ok((c, r))
}
fn rect(s: &str) -> Result<(u32, u32, u32, u32)> {
    let (a, b) = s.split_once(':').unwrap_or((s, s));
    let (x, y) = point(a)?;
    let (w, h) = point(b)?;
    if x > w || y > h || u64::from(w - x + 1) * u64::from(h - y + 1) > 1_000_000 {
        return Err(invalid("Invalid or oversized range"));
    }
    Ok((x, y, w, h))
}
fn fmt(c: &mut Cell, code: &str) {
    c.get_style_mut()
        .get_number_format_mut()
        .set_format_code(code);
}
fn clean(
    v: &str,
    trim: bool,
    collapse: bool,
    remove: bool,
    case: &Option<CaseTransform>,
) -> String {
    let mut s = v.replace('\u{a0}', " ");
    if remove {
        s.retain(|ch| !ch.is_control())
    }
    if collapse {
        s = regex::Regex::new(r"\s+")
            .unwrap()
            .replace_all(&s, " ")
            .into_owned()
    }
    if trim {
        s = s.trim().into()
    }
    match case {
        Some(CaseTransform::Upper) => s.to_uppercase(),
        Some(CaseTransform::Lower) => s.to_lowercase(),
        Some(CaseTransform::TitleCase) => title(&s),
        None => s,
    }
}
type FormulaOrigins = BTreeMap<String, BTreeSet<(u32, u32)>>;
fn apply(
    book: &mut Spreadsheet,
    op: &TransformOp,
    report: &mut TransformDiffReport,
    originals: &mut FormulaOrigins,
) -> Result<()> {
    use TransformOp::*;
    let sheet = match op {
        UnmergeCells { sheet, .. }
        | NormalizeHeaders { sheet, .. }
        | DropRows { sheet, .. }
        | DropEmptyRowsAndCols { sheet, .. }
        | CleanTextColumn { sheet, .. }
        | StandardizeDateColumn { sheet, .. }
        | StandardizeNumericColumn { sheet, .. }
        | PreserveAsTextColumn { sheet, .. }
        | FillMissingValues { sheet, .. }
        | DeduplicateRows { sheet, .. }
        | FixOrInsertFormula { sheet, .. }
        | StyleAndLayoutTable { sheet, .. } => sheet,
    };
    let s = book
        .get_sheet_by_name_mut(sheet)
        .ok_or_else(|| invalid(format!("Unknown sheet {sheet}")))?;
    let (w, h) = s.get_highest_column_and_row();
    let (header, end) = bounds(s);
    let mut drops = BTreeSet::new();
    let mut drop_cols = vec![];
    match op {
        UnmergeCells {
            range,
            fill_strategy,
            ..
        } => {
            let (x, y, right, bottom) = rect(range)?;
            if !s.get_merge_cells().iter().any(|m| m.get_range() == *range) {
                return Err(invalid("Range must match an existing merge"));
            }
            let anchor = s.get_value((x, y));
            let anchor_value = s.get_cell((x, y)).map(|v| v.get_cell_value().clone());
            s.get_merge_cells_mut().retain(|m| m.get_range() != *range);
            for c in x..=right {
                for r in y..=bottom {
                    if (c, r) != (x, y) && matches!(fill_strategy, FillStrategy::RepeatValue) {
                        if let Some(value) = &anchor_value {
                            s.get_cell_mut((c, r)).set_cell_value(value.clone());
                        }
                    }
                }
                if let FillStrategy::FlattenHeaderWithSeparator(sep) = fill_strategy {
                    let child = s.get_value((c, bottom + 1));
                    s.get_cell_mut((c, bottom + 1))
                        .set_value_string(if child.is_empty() {
                            anchor.clone()
                        } else {
                            format!("{anchor}{sep}{child}")
                        });
                }
            }
        }
        NormalizeHeaders {
            header_rows,
            target_row,
            naming_style,
            ..
        } => {
            if header_rows.is_empty()
                || header_rows
                    .iter()
                    .chain([target_row])
                    .any(|r| *r == 0 || *r > h)
            {
                return Err(invalid("Invalid header rows"));
            }
            for c in 1..=w {
                let parts: Vec<_> = header_rows
                    .iter()
                    .map(|r| s.get_value((c, *r)).trim().to_owned())
                    .filter(|x| !x.is_empty())
                    .collect();
                let v = parts.join(" ");
                s.get_cell_mut((c, *target_row))
                    .set_value_string(match naming_style {
                        HeaderStyle::TitleCase => title(&v),
                        HeaderStyle::SnakeCase => v
                            .split_whitespace()
                            .collect::<Vec<_>>()
                            .join("_")
                            .to_lowercase(),
                        HeaderStyle::KeepClean => v,
                    });
            }
        }
        DropRows { rows, .. } => {
            for r in rows {
                if *r == 0 || *r > h {
                    return Err(invalid("Invalid row"));
                }
                drops.insert(*r);
            }
        }
        DropEmptyRowsAndCols {
            preserve_preamble, ..
        } => {
            for r in (if *preserve_preamble { header + 1 } else { 1 })..=end {
                if (1..=w).all(|c| empty(s, c, r)) {
                    drops.insert(r);
                }
            }
            for c in 1..=w {
                if (1..=h).all(|r| empty(s, c, r)) {
                    drop_cols.push(c)
                }
            }
        }
        DeduplicateRows {
            key_columns, keep, ..
        } => {
            let keys = if key_columns.is_empty() {
                (1..=w).collect()
            } else {
                key_columns
                    .iter()
                    .map(|k| col(k))
                    .collect::<Result<Vec<_>>>()?
            };
            if keys.iter().any(|c| *c > w) {
                return Err(invalid("Unknown key column"));
            }
            let mut prior = BTreeMap::new();
            for r in header + 1..=end {
                let key: Vec<_> = keys
                    .iter()
                    .map(|c| {
                        s.get_cell((*c, r))
                            .map(|v| (v.get_data_type().to_owned(), value(v)))
                    })
                    .collect();
                let score = (1..=w).filter(|c| !empty(s, *c, r)).count();
                if let Some(&(old, n)) = prior.get(&key) {
                    if matches!(keep, KeepStrategy::Last)
                        || (matches!(keep, KeepStrategy::MostNonEmpty) && score > n)
                    {
                        drops.insert(old);
                    } else {
                        drops.insert(r);
                        continue;
                    }
                }
                prior.insert(key, (r, score));
            }
        }
        FixOrInsertFormula {
            cell_or_range,
            formula,
            ..
        } => {
            let f = formula
                .strip_prefix('=')
                .filter(|f| !f.trim().is_empty())
                .ok_or_else(|| invalid("Expected =formula"))?;
            validate_formula(f)?;
            let (x, y, w, h) = rect(cell_or_range)?;
            for c in x..=w {
                for r in y..=h {
                    if !s
                        .get_cell((c, r))
                        .is_some_and(|v| v.is_formula() && v.get_formula() == f)
                    {
                        if let Some(cells) = originals.get_mut(sheet) {
                            cells.remove(&(c, r));
                        }
                    }
                    s.get_cell_mut((c, r)).set_formula(f);
                }
            }
        }
        StyleAndLayoutTable {
            header_row,
            table_end_row,
            theme,
            auto_fit_columns,
            freeze_header,
            enable_autofilter,
            landscape_fit_page,
            ..
        } => {
            if *header_row == 0 || header_row > table_end_row || *table_end_row > h {
                return Err(invalid("Invalid table bounds"));
            }
            super::formatter::layout(
                s,
                *header_row,
                *table_end_row,
                theme,
                *auto_fit_columns,
                *freeze_header,
                *enable_autofilter,
                *landscape_fit_page,
            );
        }
        CleanTextColumn { column, .. }
        | StandardizeDateColumn { column, .. }
        | StandardizeNumericColumn { column, .. }
        | PreserveAsTextColumn { column, .. }
        | FillMissingValues { column, .. } => {
            let c = col(column)?;
            if c > w {
                return Err(invalid("Unknown column"));
            }
            let mut last = None;
            for r in header + 1..=end {
                let pos = (c, r);
                if s.get_cell(pos).is_some_and(Cell::is_formula) {
                    last = None;
                    continue;
                }
                let v = s.get_value(pos);
                if v.is_empty() && !matches!(op, FillMissingValues { .. }) {
                    continue;
                }
                if matches!(
                    op,
                    StandardizeDateColumn { .. } | StandardizeNumericColumn { .. }
                ) && s
                    .get_cell(pos)
                    .is_some_and(|cell| cell.get_data_type() == "s")
                    && v.trim().len() > 1
                    && v.trim().starts_with('0')
                    && v.trim().bytes().all(|b| b.is_ascii_digit())
                {
                    return Err(invalid(format!(
                        "{}{} contains a leading-zero identifier; preserve it as text",
                        column, r
                    )));
                }
                match op {
                    CleanTextColumn {
                        trim,
                        collapse_spaces,
                        remove_non_printable,
                        case_transform,
                        ..
                    } => {
                        if s.get_cell(pos).is_some_and(|v| v.get_data_type() == "s") {
                            let next = clean(
                                &v,
                                *trim,
                                *collapse_spaces,
                                *remove_non_printable,
                                case_transform,
                            );
                            if next != v {
                                s.get_cell_mut(pos).set_value_string(next);
                            }
                        }
                    }
                    StandardizeDateColumn {
                        input_hints,
                        excel_number_format,
                        ..
                    } => {
                        let n = date(&v, input_hints)
                            .map(|d| {
                                (d - chrono::NaiveDate::from_ymd_opt(1899, 12, 30).unwrap())
                                    .num_days()
                            })
                            .or_else(|| v.trim().parse::<i64>().ok());
                        if let Some(n) = n.filter(|n| (1..=2958465).contains(n)) {
                            let cell = s.get_cell_mut(pos);
                            cell.set_value_number(n as f64);
                            fmt(cell, excel_number_format);
                        } else if report.warnings.len() < 100 {
                            report.warnings.push(format!(
                                "{sheet}!{column}{r}: could not parse {v:?} as a date"
                            ));
                        }
                    }
                    StandardizeNumericColumn {
                        strip_currency_symbols,
                        decimal_separator,
                        thousand_separator,
                        excel_number_format,
                        ..
                    } => {
                        if decimal_separator == thousand_separator {
                            return Err(invalid("Separators must differ"));
                        }
                        let mut t = v.trim();
                        if *strip_currency_symbols {
                            t = t
                                .trim_start_matches("Rp")
                                .trim_start_matches(['$', '€'])
                                .trim()
                        }
                        let n = s
                            .get_cell(pos)
                            .and_then(Cell::get_value_number)
                            .or_else(|| parse_number(t, *decimal_separator, *thousand_separator));
                        if let Some(n) = n.filter(|n| n.is_finite()) {
                            let cell = s.get_cell_mut(pos);
                            cell.set_value_number(n);
                            fmt(cell, excel_number_format);
                        } else if report.warnings.len() < 100 {
                            report.warnings.push(format!(
                                "{sheet}!{column}{r}: could not parse {v:?} as a number"
                            ));
                        }
                    }
                    PreserveAsTextColumn {
                        normalize_phone_prefix,
                        ..
                    } => {
                        let mut t = if s.get_cell(pos).is_some_and(|v| v.get_data_type() == "n") {
                            s.get_formatted_value(pos)
                        } else {
                            v
                        };
                        if let Some(prefix) = normalize_phone_prefix {
                            if t.starts_with('0') {
                                t = format!("{prefix}{}", &t[1..])
                            }
                        }
                        let cell = s.get_cell_mut(pos);
                        cell.set_value_string(t);
                        fmt(cell, "@");
                    }
                    FillMissingValues { strategy, .. } => {
                        if !v.is_empty() {
                            last = s.get_cell(pos).map(|v| v.get_cell_value().clone());
                            continue;
                        }
                        match strategy {
                            MissingStrategy::NumericZero => {
                                s.get_cell_mut(pos).set_value_number(0);
                            }
                            MissingStrategy::Constant(v) => {
                                s.get_cell_mut(pos).set_value_string(v);
                            }
                            MissingStrategy::ForwardFill => {
                                if let Some(v) = &last {
                                    s.get_cell_mut(pos).set_cell_value(v.clone());
                                }
                            }
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
    // Keep the identity of surviving formulas when row or column deletions shift their addresses.
    if !drops.is_empty() || !drop_cols.is_empty() {
        if let Some(cells) = originals.get_mut(sheet) {
            let rows: Vec<u32> = drops.iter().copied().collect();
            *cells = cells
                .iter()
                .filter_map(|&(c, r)| {
                    let row = rows.binary_search(&r).err()? as u32;
                    let column = drop_cols.binary_search(&c).err()? as u32;
                    Some((c - column, r - row))
                })
                .collect();
        }
    }
    report.rows_removed += drops.len() as u32;
    for r in drops.into_iter().rev() {
        book.remove_row(sheet, &r, &1)
    }
    for c in drop_cols.into_iter().rev() {
        book.remove_column_by_index(sheet, &c, &1)
    }
    Ok(())
}
fn validate_formula(expression: &str) -> Result<()> {
    let mut stack = Vec::new();
    let mut quoted = None;
    let mut chars = expression.chars().peekable();
    while let Some(ch) = chars.next() {
        if let Some(delimiter) = quoted {
            if ch == delimiter {
                if chars.peek() == Some(&delimiter) {
                    chars.next();
                } else {
                    quoted = None;
                }
            }
            continue;
        }
        match ch {
            '"' | '\'' => quoted = Some(ch),
            '(' => stack.push(')'),
            '[' => stack.push(']'),
            '{' => stack.push('}'),
            ')' | ']' | '}' if stack.pop() != Some(ch) => {
                return Err(invalid("Mismatched formula delimiter"))
            }
            _ => {}
        }
    }
    if quoted.is_some()
        || !stack.is_empty()
        || expression
            .trim_end()
            .ends_with(['+', '-', '*', '/', '^', '&', '=', ',', ';'])
    {
        return Err(invalid("Incomplete formula"));
    }
    Ok(())
}
fn parse_number(s: &str, decimal: char, group: char) -> Option<f64> {
    let (unsigned, sign) = match s.strip_prefix('-') {
        Some(v) => (v, -1.),
        None => (s.strip_prefix('+').unwrap_or(s), 1.),
    };
    let (whole, fraction) = unsigned
        .split_once(decimal)
        .map_or((unsigned, None), |(w, f)| (w, Some(f)));
    let groups = whole.split(group).collect::<Vec<_>>();
    if groups
        .iter()
        .any(|g| g.is_empty() || !g.bytes().all(|b| b.is_ascii_digit()))
        || groups.len() > 1 && (groups[0].len() > 3 || groups[1..].iter().any(|g| g.len() != 3))
        || fraction.is_some_and(|f| f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    let mut normalized = groups.join("");
    if let Some(f) = fraction {
        normalized.push('.');
        normalized.push_str(f)
    }
    normalized.parse::<f64>().ok().map(|n| n * sign)
}
fn empty(s: &Worksheet, c: u32, r: u32) -> bool {
    s.get_cell((c, r))
        .map_or(true, |v| !v.is_formula() && v.get_value().is_empty())
}
fn value(c: &Cell) -> String {
    if c.is_formula() {
        format!("={}", c.get_formula())
    } else {
        c.get_value().into_owned()
    }
}
#[derive(Debug, Serialize)]
pub struct CellDiff {
    pub sheet: String,
    pub coord: String,
    pub old_value: String,
    pub new_value: String,
    pub old_format: String,
    pub new_format: String,
    pub reason: String,
}
#[derive(Debug, Serialize, Default)]
pub struct TransformDiffReport {
    pub cells_modified: usize,
    pub rows_removed: u32,
    pub columns_standardized: usize,
    pub formulas_preserved: usize,
    pub formulas_added: usize,
    pub samples: Vec<CellDiff>,
    pub warnings: Vec<String>,
}
pub fn preview(
    book: &Spreadsheet,
    plan: &TransformPlan,
) -> Result<(Spreadsheet, TransformDiffReport)> {
    let mut next = book.clone();
    let mut originals: FormulaOrigins = book
        .get_sheet_collection()
        .iter()
        .map(|s| {
            let cells = s
                .get_cell_collection()
                .into_iter()
                .filter(|v| v.is_formula())
                .map(|v| {
                    (
                        *v.get_coordinate().get_col_num(),
                        *v.get_coordinate().get_row_num(),
                    )
                })
                .collect();
            (s.get_name().to_owned(), cells)
        })
        .collect();
    let mut columns = BTreeSet::new();
    let mut report = TransformDiffReport::default();
    for op in &plan.operations {
        apply(&mut next, op, &mut report, &mut originals)?;
        match op {
            TransformOp::StandardizeDateColumn { sheet, column, .. }
            | TransformOp::StandardizeNumericColumn { sheet, column, .. }
            | TransformOp::PreserveAsTextColumn { sheet, column, .. } => {
                columns.insert((sheet, column));
            }
            _ => {}
        }
    }
    report.columns_standardized = columns.len();
    for a in book.get_sheet_collection() {
        let b = next.get_sheet_by_name(a.get_name()).unwrap();
        let coords: BTreeSet<_> = a
            .get_cell_collection()
            .into_iter()
            .chain(b.get_cell_collection())
            .map(|v| {
                (
                    *v.get_coordinate().get_row_num(),
                    *v.get_coordinate().get_col_num(),
                )
            })
            .collect();
        for (r, c) in coords {
            let old = a.get_cell((c, r));
            let new = b.get_cell((c, r));
            let f = |v: Option<&Cell>| {
                v.and_then(|v| v.get_style().get_number_format())
                    .map_or("General".to_owned(), |n| n.get_format_code().into())
            };
            let ov = old.map(value).unwrap_or_default();
            let nv = new.map(value).unwrap_or_default();
            if new.is_some_and(Cell::is_formula) {
                if originals[a.get_name()].contains(&(c, r)) {
                    report.formulas_preserved += 1
                } else {
                    report.formulas_added += 1
                }
            }
            if ov != nv
                || f(old) != f(new)
                || old.map(Cell::get_data_type) != new.map(Cell::get_data_type)
                || old.map(Cell::get_style) != new.map(Cell::get_style)
            {
                report.cells_modified += 1;
                if report.samples.len() < 100 {
                    report.samples.push(CellDiff {
                        sheet: a.get_name().into(),
                        coord: format!("{}{r}", letter(c)),
                        old_value: ov,
                        new_value: nv,
                        old_format: f(old),
                        new_format: f(new),
                        reason: plan.summary.clone(),
                    });
                }
            }
        }
    }
    Ok((next, report))
}
pub fn save(book: &Spreadsheet, source: &Path, output: &Path, backup: bool) -> Result<()> {
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let temp = tempfile::Builder::new()
        .suffix(".xlsx")
        .tempfile_in(parent)?;
    umya_spreadsheet::writer::xlsx::write(book, temp.path()).map_err(invalid)?;
    if backup {
        let original = if output.exists() { output } else { source };
        let name = original
            .file_name()
            .ok_or_else(|| invalid("Missing filename"))?
            .to_string_lossy();
        let backup = original.with_file_name(format!(
            "{name}.bak.{}.xlsx",
            chrono::Utc::now().format("%Y%m%dT%H%M%S%9fZ")
        ));
        std::fs::copy(original, backup)?;
    }
    temp.as_file().sync_all()?;
    temp.persist(output).map_err(invalid)?;
    Ok(())
}
