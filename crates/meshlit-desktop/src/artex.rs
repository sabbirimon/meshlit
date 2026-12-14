// SPDX-License-Identifier: Apache-2.0
//! Offline review of an existing findings export.
use serde::Serialize;
use serde_json::Value;
use std::{fs, io::Read, path::Path};

const MAX_BYTES: u64 = 2 * 1024 * 1024;
pub const LEVELS: [&str; 6] = ["Critical", "High", "Medium", "Low", "Info", "Unknown"];
#[derive(Serialize)]
pub struct Finding {
    pub title: String,
    pub severity: String,
    pub status: String,
    pub verification: String,
    pub summary: String,
}
#[derive(Serialize)]
pub struct Report {
    pub findings: Vec<Finding>,
    pub skipped: usize,
    pub overview: String,
}
fn field(v: &Value, keys: &[&str], limit: usize) -> String {
    keys.iter()
        .filter_map(|k| v.get(*k)?.as_str())
        .map(str::trim)
        .find(|s| !s.is_empty())
        .unwrap_or("")
        .chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .take(limit)
        .collect()
}
fn parse(bytes: &[u8]) -> Result<Report, String> {
    let root: Value = serde_json::from_slice(bytes)
        .map_err(|_| "Invalid JSON. Choose an ARTEX findings export.")?;
    let rows = match &root {
        Value::Array(a) => a.as_slice(),
        Value::Object(obj) => match obj.get("items").or_else(|| obj.get("findings")) {
            Some(Value::Array(a)) => a.as_slice(),
            Some(_) => return Err("The findings field must be a list.".into()),
            None => std::slice::from_ref(&root),
        },
        _ => return Err("Expected a finding, list, or findings envelope.".into()),
    };
    if rows.len() > 2000 {
        return Err("Export up to 2,000 findings per file.".into());
    }
    let (mut findings, mut skipped) = (Vec::new(), 0);
    let mut counts = [0usize; 6];
    for item in rows {
        let title = field(item, &["name", "title", "vulnclass", "vuln_class"], 180);
        let summary = field(item, &["summary", "report", "evidence"], 4096);
        if title.is_empty() && summary.is_empty() {
            skipped += 1;
            continue;
        }
        let raw = field(item, &["severity"], 30);
        let index = match raw.to_ascii_lowercase().as_str() {
            "critical" | "crit" => 0,
            "high" => 1,
            "medium" | "moderate" | "med" => 2,
            "low" => 3,
            "info" | "informational" | "information" => 4,
            _ => 5,
        };
        counts[index] += 1;
        findings.push(Finding {
            title: if title.is_empty() {
                "Untitled finding".into()
            } else {
                title
            },
            severity: LEVELS[index].into(),
            status: field(item, &["status", "report_state"], 100),
            verification: field(item, &["verification_status"], 100),
            summary,
        });
    }
    if findings.is_empty() && skipped > 0 {
        return Err("No readable findings in this export.".into());
    }
    let totals = LEVELS
        .iter()
        .zip(counts)
        .filter(|(_, n)| *n > 0)
        .map(|(s, n)| format!("{s} {n}"))
        .collect::<Vec<_>>()
        .join(", ");
    let overview = format!(
        "ARTEX export: {} findings, {} unreadable. {}",
        findings.len(),
        skipped,
        totals
    );
    Ok(Report {
        findings,
        skipped,
        overview,
    })
}
pub fn load(path: &Path) -> Result<Report, String> {
    if !fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() <= MAX_BYTES) {
        return Err("Choose a regular JSON file up to 2 MiB.".into());
    }
    let file = fs::File::open(path).map_err(|_| "Cannot open the selected report.")?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Cannot read the selected report.")?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("Report exceeds 2 MiB.".into());
    }
    parse(&bytes)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supports_exports_without_disclosing_details_in_counts() {
        for json in [
            r#"{"name":"private asset","severity":"HIGH"}"#,
            r#"[{"title":"private asset","severity":"HIGH"}]"#,
            r#"{"items":[{"name":"private asset","severity":"HIGH"}]}"#,
            r#"{"findings":[{"name":"private asset","severity":"HIGH"}]}"#,
        ] {
            let r = parse(json.as_bytes()).unwrap();
            assert_eq!(r.findings.len(), 1);
            assert!(r.overview.contains("High 1"));
            assert!(!r.overview.contains("private"));
        }
    }
    #[test]
    fn empty_and_malformed_exports_are_distinct() {
        assert!(parse(b"[]").unwrap().findings.is_empty());
        assert!(parse(br#"{"items":1}"#).is_err());
        assert!(parse(b"bad").is_err());
        let r = parse(br#"[1,{"summary":"hello"}]"#).unwrap();
        assert_eq!(r.skipped, 1);
        assert_eq!(r.findings[0].severity, "Unknown");
    }
}
