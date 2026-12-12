use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct TransformPlan {
    pub summary: String,
    pub operations: Vec<TransformOp>,
}
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub enum FillStrategy {
    None,
    RepeatValue,
    FlattenHeaderWithSeparator(String),
}
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub enum HeaderStyle {
    TitleCase,
    SnakeCase,
    KeepClean,
}
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub enum CaseTransform {
    Upper,
    Lower,
    TitleCase,
}
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub enum MissingStrategy {
    ForwardFill,
    Constant(String),
    NumericZero,
}
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub enum KeepStrategy {
    First,
    Last,
    MostNonEmpty,
}
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub enum TableTheme {
    Blue,
    Green,
    Slate,
}
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "op", deny_unknown_fields)]
pub enum TransformOp {
    UnmergeCells {
        sheet: String,
        range: String,
        fill_strategy: FillStrategy,
    },
    NormalizeHeaders {
        sheet: String,
        header_rows: Vec<u32>,
        target_row: u32,
        naming_style: HeaderStyle,
    },
    DropRows {
        sheet: String,
        rows: Vec<u32>,
    },
    DropEmptyRowsAndCols {
        sheet: String,
        preserve_preamble: bool,
    },
    CleanTextColumn {
        sheet: String,
        column: String,
        trim: bool,
        collapse_spaces: bool,
        remove_non_printable: bool,
        case_transform: Option<CaseTransform>,
    },
    StandardizeDateColumn {
        sheet: String,
        column: String,
        input_hints: Vec<String>,
        excel_number_format: String,
    },
    StandardizeNumericColumn {
        sheet: String,
        column: String,
        strip_currency_symbols: bool,
        decimal_separator: char,
        thousand_separator: char,
        excel_number_format: String,
    },
    PreserveAsTextColumn {
        sheet: String,
        column: String,
        normalize_phone_prefix: Option<String>,
    },
    FillMissingValues {
        sheet: String,
        column: String,
        strategy: MissingStrategy,
    },
    DeduplicateRows {
        sheet: String,
        key_columns: Vec<String>,
        keep: KeepStrategy,
    },
    FixOrInsertFormula {
        sheet: String,
        cell_or_range: String,
        formula: String,
    },
    StyleAndLayoutTable {
        sheet: String,
        header_row: u32,
        table_end_row: u32,
        theme: TableTheme,
        auto_fit_columns: bool,
        freeze_header: bool,
        enable_autofilter: bool,
        landscape_fit_page: bool,
    },
}
pub fn title(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let mut c = word.chars();
            c.next()
                .map(|v| v.to_uppercase().to_string() + &c.as_str().to_lowercase())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}
pub fn date(s: &str, hints: &[String]) -> Option<chrono::NaiveDate> {
    use chrono::NaiveDate;
    let s = s.trim();
    for f in hints
        .iter()
        .map(String::as_str)
        .chain(["%Y-%m-%d", "%d/%m/%Y", "%m/%d/%Y"])
    {
        let fmt = match f {
            "MDY" | "MM/DD/YYYY" => "%m/%d/%Y",
            "DMY" | "DD/MM/YYYY" => "%d/%m/%Y",
            _ => f,
        };
        if let Ok(d) = NaiveDate::parse_from_str(s, fmt) {
            return Some(d);
        }
    }
    let p: Vec<_> = s.split_whitespace().collect();
    if p.len() == 3 {
        let names = [
            "januari jan",
            "februari feb",
            "maret mar",
            "april apr",
            "mei",
            "juni jun",
            "juli jul",
            "agustus agu ags",
            "september sep",
            "oktober okt",
            "november nov",
            "desember des",
        ];
        let month = names
            .iter()
            .position(|v| v.split_whitespace().any(|m| m.eq_ignore_ascii_case(p[1])))?;
        return NaiveDate::from_ymd_opt(p[2].parse().ok()?, month as u32 + 1, p[0].parse().ok()?);
    }
    None
}
