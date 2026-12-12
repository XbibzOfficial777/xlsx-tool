use std::{
    io::{BufRead, Write},
    path::Path,
};
use xlsxrefine_core::{
    error::{invalid, Result},
    providers::Config,
};
pub async fn run(path: &Path, cfg: &Config) -> Result<()> {
    let dir = tempfile::tempdir()?;
    let working = dir.path().join("working.xlsx");
    std::fs::copy(path, &working)?;
    let mut history = vec![];
    let mut undo = vec![];
    println!("Workbook chat · /undo · /save PATH · /quit");
    loop {
        print!("> ");
        std::io::stdout().flush()?;
        let mut line = String::new();
        if std::io::stdin().lock().read_line(&mut line)? == 0 {
            break;
        }
        let s = line.trim();
        if s == "/quit" {
            break;
        }
        if s.is_empty() {
            continue;
        }
        if s == "/undo" {
            if let Some(p) = undo.pop() {
                std::fs::copy(p, &working)?;
                history.clear();
                println!("Restored previous workbook.");
            }
            continue;
        }
        if let Some(out) = s.strip_prefix("/save ") {
            let out = Path::new(out);
            if out.exists() {
                return Err(invalid("Choose a new export filename"));
            }
            std::fs::copy(&working, out)?;
            println!("Saved {}", out.display());
            continue;
        }
        let before = dir.path().join(format!("before-{}.xlsx", undo.len()));
        std::fs::copy(&working, &before)?;
        if super::clean::run(cfg, &working, &working, s, false, false, &mut history).await? {
            undo.push(before)
        }
    }
    Ok(())
}
