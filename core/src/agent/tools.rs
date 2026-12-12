use crate::{
    error::{invalid, Result},
    excel::{
        self,
        profiler::{bounds, col, letter},
        TransformDiffReport, TransformPlan,
    },
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use umya_spreadsheet::Spreadsheet;
pub fn schemas() -> Value {
    let make = |name: &str, desc: &str, props: Value, required: Value| json!({"type":"function","function":{"name":name,"description":desc,"parameters":{"type":"object","properties":props,"required":required,"additionalProperties":false}}});
    let text = json!({"type":"string"});
    let integer = json!({"type":"integer","minimum":1});
    let mut plan = serde_json::to_value(schemars::schema_for!(TransformPlan)).unwrap();
    plan.as_object_mut().unwrap().remove("$schema");
    json!([make("inspect_workbook_profile","Inspect structure, column types, and anomalies",json!({}),json!([])),
 make("read_sheet_slice","Read up to 60 rows with coordinates, values, and formulas",json!({"sheet":text,"start_row":integer,"end_row":integer,"columns":{"type":"array","items":text}}),json!(["sheet","start_row","end_row"])),
 make("analyze_column_values","Profile value frequencies and extremes",json!({"sheet":text,"column":text,"top_n":integer}),json!(["sheet","column","top_n"])),
 make("search_workbook","Search workbook values or formulas",json!({"sheet":text,"query":text,"is_regex":{"type":"boolean"}}),json!(["query","is_regex"])),
 {"type":"function","function":{"name":"preview_transform_plan","description":"Validate and preview deterministic workbook operations","parameters":plan}},
 make("commit_transform_plan","Request confirmation and commit a preview",json!({"plan_id":text}),json!(["plan_id"]))])
}
pub struct Preview {
    pub id: String,
    pub book: Spreadsheet,
    pub diff: TransformDiffReport,
    pub plan: TransformPlan,
}
pub struct Session {
    pub book: Spreadsheet,
    pub pending: Option<Preview>,
    pub size: u64,
}
fn field<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str()
        .ok_or_else(|| invalid(format!("Expected {k} string")))
}
fn integer(v: &Value, k: &str) -> Result<u32> {
    v[k].as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| *n > 0)
        .ok_or_else(|| invalid(format!("Expected positive {k}")))
}
impl Session {
    pub fn query(&mut self, name: &str, a: &Value) -> Result<Value> {
        let sheet = || {
            self.book
                .get_sheet_by_name(field(a, "sheet")?)
                .ok_or_else(|| invalid("Unknown worksheet"))
        };
        match name {
            "inspect_workbook_profile" => Ok(excel::profiler::profile(&self.book, self.size)),
            "read_sheet_slice" => {
                let s = sheet()?;
                let start = integer(a, "start_row")?;
                let end = integer(a, "end_row")?
                    .min(start.saturating_add(59))
                    .min(s.get_highest_row());
                let cols = if let Some(v) = a["columns"].as_array() {
                    v.iter()
                        .map(|v| col(v.as_str().unwrap_or("")))
                        .collect::<Result<Vec<_>>>()?
                } else {
                    (1..=s.get_highest_column()).collect()
                };
                let mut rows = vec![];
                for r in start..=end {
                    let mut cells = vec![];
                    for c in &cols {
                        let v = s.get_cell((*c, r));
                        cells.push(json!({"coord":format!("{}{r}",letter(*c)),"value":s.get_value((*c,r)),"type":v.map(|v|v.get_data_type()),"formula":v.filter(|v|v.is_formula()).map(|v|v.get_formula())}));
                    }
                    rows.push(cells)
                }
                Ok(json!(rows))
            }
            "analyze_column_values" => {
                let s = sheet()?;
                let c = col(field(a, "column")?)?;
                let (header, end) = bounds(s);
                let mut counts = BTreeMap::new();
                let mut null = 0;
                let mut nums = vec![];
                let mut mismatch = vec![];
                let email = s.get_value((c, header)).to_lowercase().contains("email");
                let pattern = regex::Regex::new(r"^[^@\s]+@[^@\s]+\.[^@\s]+$").unwrap();
                for r in header + 1..=end {
                    let v = s.get_value((c, r));
                    if v.is_empty() {
                        null += 1;
                    } else {
                        if let Ok(n) = v.parse::<f64>() {
                            if n.is_finite() {
                                nums.push(n)
                            }
                        }
                        if email && !pattern.is_match(&v) && mismatch.len() < 8 {
                            mismatch.push(v.clone())
                        }
                        *counts.entry(v).or_insert(0u32) += 1
                    }
                }
                let min = counts.keys().next().cloned();
                let max = counts.keys().last().cloned();
                let mut top: Vec<_> = counts.into_iter().collect();
                top.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
                top.truncate(integer(a, "top_n")?.min(100) as usize);
                nums.sort_by(f64::total_cmp);
                Ok(
                    json!({"frequency":top,"null_ratio":f64::from(null)/f64::from(end.saturating_sub(header).max(1)),"min":nums.first().map(|v|json!(v)).unwrap_or(json!(min)),"max":nums.last().map(|v|json!(v)).unwrap_or(json!(max)),"regex_mismatches":mismatch}),
                )
            }
            "search_workbook" => {
                let q = field(a, "query")?;
                let re = regex::Regex::new(&if a["is_regex"] == true {
                    q.into()
                } else {
                    regex::escape(q)
                })
                .map_err(invalid)?;
                let mut found = vec![];
                for s in self.book.get_sheet_collection() {
                    if a["sheet"].as_str().is_some_and(|v| v != s.get_name()) {
                        continue;
                    }
                    for c in s.get_cell_collection_sorted() {
                        if re.is_match(&c.get_value())
                            || (c.is_formula() && re.is_match(c.get_formula()))
                        {
                            found.push(json!({"sheet":s.get_name(),"coord":c.get_coordinate().get_coordinate(),"value":c.get_value(),"formula":c.get_formula()}));
                            if found.len() == 100 {
                                return Ok(json!({"matches":found,"limit":100}));
                            }
                        }
                    }
                }
                Ok(json!({"matches":found}))
            }
            "preview_transform_plan" => {
                let plan: TransformPlan = serde_json::from_value(a.clone())?;
                let (book, diff) = excel::preview(&self.book, &plan)?;
                let id = uuid::Uuid::new_v4().to_string();
                let result = json!({"plan_id":id,"diff":diff});
                self.pending = Some(Preview {
                    id,
                    book,
                    diff,
                    plan,
                });
                Ok(result)
            }
            _ => Err(invalid("Unknown workbook tool")),
        }
    }
}
