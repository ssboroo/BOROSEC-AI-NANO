use anyhow::Result;
use clap::Args;
use serde::Serialize;
use serde_json::Value;
use std::{path::{Path, PathBuf}, process::Command};

#[derive(Args)]
pub struct EngineArgs {
    /// File to scan. Directory scanning is intentionally not enabled yet.
    pub path: PathBuf,
    /// Reviewed YARA-X source rules file or directory.
    #[arg(long)]
    pub yara_rules: Option<PathBuf>,
    #[arg(long, default_value = "yr")]
    pub yara_bin: String,
    #[arg(long, default_value = "clamscan")]
    pub clamav_bin: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Verdict { Threat, NoMatch, Unavailable, Error }

#[derive(Debug, Serialize)]
pub struct EngineResult {
    pub engine: &'static str,
    pub verdict: Verdict,
    pub details: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct EngineReport {
    pub target: String,
    pub results: Vec<EngineResult>,
    pub overall: Verdict,
    pub note: &'static str,
}

fn unavailable(engine: &'static str, error: impl ToString) -> EngineResult {
    EngineResult { engine, verdict: Verdict::Unavailable, details: vec![error.to_string()] }
}

fn collect_yara_matches(value: &Value, matches: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::Array(rules)) = map.get("rules") {
                for rule in rules {
                    if let Some(name) = rule.get("identifier").and_then(Value::as_str) {
                        matches.push(name.to_owned());
                    }
                }
            }
            for child in map.values() { collect_yara_matches(child, matches); }
        }
        Value::Array(items) => for item in items { collect_yara_matches(item, matches); },
        _ => {}
    }
}

fn yara_result(bin: &str, rules: &Path, target: &Path) -> EngineResult {
    if !rules.exists() {
        return unavailable("yara_x", format!("rules path does not exist: {}", rules.display()));
    }
    let output = match Command::new(bin)
        .arg("scan").arg("--output-format").arg("json")
        .arg("--threads").arg("1").arg("--timeout").arg("30")
        .arg(rules).arg(target).output() {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound =>
            return unavailable("yara_x", format!("yr executable not found: {bin}")),
        Err(error) => return EngineResult { engine: "yara_x", verdict: Verdict::Error, details: vec![error.to_string()] },
    };
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    if !output.status.success() {
        return EngineResult { engine: "yara_x", verdict: Verdict::Error,
            details: vec![format!("yr exited with {}; {}", output.status, stdout.trim())] };
    }
    match serde_json::from_str::<Value>(&stdout) {
        Ok(value) => {
            let mut matches = Vec::new();
            collect_yara_matches(&value, &mut matches);
            EngineResult { engine: "yara_x",
                verdict: if matches.is_empty() { Verdict::NoMatch } else { Verdict::Threat },
                details: matches }
        }
        Err(error) => EngineResult { engine: "yara_x", verdict: Verdict::Error,
            details: vec![format!("could not parse YARA-X JSON output: {error}")] },
    }
}

fn clamav_result(bin: &str, target: &Path) -> EngineResult {
    let output = match Command::new(bin).arg("--no-summary").arg(target).output() {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound =>
            return unavailable("clamav", format!("clamscan executable not found: {bin}")),
        Err(error) => return EngineResult { engine: "clamav", verdict: Verdict::Error, details: vec![error.to_string()] },
    };
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let detections: Vec<String> = stdout.lines().chain(stderr.lines())
        .filter(|line| line.contains(" FOUND")).map(str::to_owned).collect();
    match output.status.code() {
        Some(0) => EngineResult { engine: "clamav", verdict: Verdict::NoMatch, details: vec!["ClamAV scan completed without a detection.".into()] },
        Some(1) => EngineResult { engine: "clamav", verdict: Verdict::Threat,
            details: if detections.is_empty() { vec!["ClamAV reported infected content (exit code 1).".into()] } else { detections } },
        code => EngineResult { engine: "clamav", verdict: Verdict::Error,
            details: vec![format!("ClamAV did not complete successfully (exit code {code:?}): {}", stderr.trim())] },
    }
}

pub fn run(args: EngineArgs) -> Result<EngineReport> {
    anyhow::ensure!(args.path.is_file(), "target must be an existing regular file: {}", args.path.display());
    let mut results = Vec::new();
    if let Some(rules) = args.yara_rules.as_deref() {
        results.push(yara_result(&args.yara_bin, rules, &args.path));
    } else {
        results.push(unavailable("yara_x", "no reviewed rules path configured"));
    }
    results.push(clamav_result(&args.clamav_bin, &args.path));
    let overall = if results.iter().any(|r| r.verdict == Verdict::Threat) {
        Verdict::Threat
    } else if results.iter().all(|r| r.verdict == Verdict::NoMatch) {
        Verdict::NoMatch
    } else if results.iter().any(|r| r.verdict == Verdict::Error) {
        Verdict::Error
    } else { Verdict::Unavailable };
    Ok(EngineReport {
        target: args.path.display().to_string(), results, overall,
        note: "No-match means only that configured engines found no matching signature. Unavailable or error is never treated as clean. No files were modified or deleted.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_yara_json_matches() {
        let value: Value = serde_json::json!({"path":"sample.bin","rules":[{"identifier":"Test_Rule"}]});
        let mut matches = Vec::new();
        collect_yara_matches(&value, &mut matches);
        assert_eq!(matches, vec!["Test_Rule"]);
    }
    #[test]
    fn empty_yara_rules_are_no_match() {
        let value: Value = serde_json::json!({"path":"sample.bin","rules":[]});
        let mut matches = Vec::new();
        collect_yara_matches(&value, &mut matches);
        assert!(matches.is_empty());
    }
    #[test]
    fn missing_engine_is_not_clean() {
        assert_eq!(unavailable("clamav", "not installed").verdict, Verdict::Unavailable);
    }
}
