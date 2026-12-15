use anyhow::{Context, Result};
use clap::Args;
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::Serialize;
use std::{collections::VecDeque, path::PathBuf, sync::mpsc, thread, time::{Duration, Instant}};

#[derive(Args)]
pub struct MonitorArgs {
    /// Directory to observe recursively.
    pub path: PathBuf,
    /// Number of relevant file events inside the observation window before an alert.
    #[arg(long, default_value_t = 30)]
    pub threshold: usize,
    /// Observation window in seconds.
    #[arg(long, default_value_t = 10)]
    pub window_seconds: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChangeKind { Create, Modify, Remove, Rename, Other }

#[derive(Clone, Debug)]
struct TimedChange { at: Instant, kind: ChangeKind, path: String }

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Risk { Normal, Elevated }

#[derive(Debug, Serialize)]
pub struct BehaviorAlert {
    pub risk: Risk,
    pub events_in_window: usize,
    pub unique_paths: usize,
    pub destructive_events: usize,
    pub message: String,
}

struct Detector {
    events: VecDeque<TimedChange>,
    window: Duration,
    threshold: usize,
}

impl Detector {
    fn new(window: Duration, threshold: usize) -> Self {
        Self { events: VecDeque::new(), window, threshold: threshold.max(1) }
    }

    fn ingest(&mut self, kind: ChangeKind, path: String, now: Instant) -> Option<BehaviorAlert> {
        if kind == ChangeKind::Other { return None; }
        self.events.push_back(TimedChange { at: now, kind, path });
        while self.events.front().is_some_and(|event| now.duration_since(event.at) > self.window) {
            self.events.pop_front();
        }
        let unique_paths = self.events.iter().map(|event| event.path.as_str())
            .collect::<std::collections::HashSet<_>>().len();
        let destructive_events = self.events.iter()
            .filter(|event| matches!(event.kind, ChangeKind::Remove | ChangeKind::Rename)).count();
        let count = self.events.len();
        if count >= self.threshold && unique_paths >= (self.threshold / 2).max(2)
            && destructive_events * 3 >= count {
            Some(BehaviorAlert {
                risk: Risk::Elevated,
                events_in_window: count,
                unique_paths,
                destructive_events,
                message: "Rapid file changes with repeated delete/rename activity may indicate ransomware. Review the activity; no process was stopped and no files were changed by BOROSEC.".into(),
            })
        } else { None }
    }
}

fn classify(event: &Event) -> ChangeKind {
    use notify::event::{ModifyKind, RenameMode};
    match &event.kind {
        EventKind::Create(_) => ChangeKind::Create,
        EventKind::Remove(_) => ChangeKind::Remove,
        EventKind::Modify(ModifyKind::Name(RenameMode::Any | RenameMode::Both | RenameMode::From | RenameMode::To)) => ChangeKind::Rename,
        EventKind::Modify(_) => ChangeKind::Modify,
        _ => ChangeKind::Other,
    }
}

pub fn run(args: MonitorArgs) -> Result<()> {
    anyhow::ensure!(args.path.is_dir(), "monitor target must be an existing directory");
    anyhow::ensure!(args.threshold >= 4, "threshold must be at least 4");
    anyhow::ensure!(args.window_seconds > 0, "window_seconds must be positive");
    let (tx, rx) = mpsc::channel();
    let mut watcher: RecommendedWatcher = Watcher::new(tx, Config::default())
        .context("create filesystem watcher")?;
    watcher.watch(&args.path, RecursiveMode::Recursive)
        .with_context(|| format!("watch {}", args.path.display()))?;
    println!("BOROSEC ransomware behavior monitor started: {}", args.path.display());
    println!("Alert-only heuristic; Ctrl+C to stop. No automatic process termination or file action.");
    let mut detector = Detector::new(Duration::from_secs(args.window_seconds), args.threshold);
    loop {
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(Ok(event)) => {
                let kind = classify(&event);
                for path in event.paths {
                    if let Some(alert) = detector.ingest(kind, path.display().to_string(), Instant::now()) {
                        println!("{}", serde_json::to_string(&alert)?);
                    }
                }
            }
            Ok(Err(error)) => eprintln!("filesystem telemetry error: {error}"),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => anyhow::bail!("filesystem watcher disconnected"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alerts_on_fast_multi_file_delete_and_rename_burst() {
        let mut detector = Detector::new(Duration::from_secs(10), 6);
        let now = Instant::now();
        let mut alert = None;
        for index in 0..6 {
            let kind = if index < 3 { ChangeKind::Remove } else { ChangeKind::Rename };
            alert = detector.ingest(kind, format!("file-{index}.dat"), now);
        }
        assert_eq!(alert.unwrap().risk, Risk::Elevated);
    }

    #[test]
    fn ignores_events_outside_the_time_window() {
        let mut detector = Detector::new(Duration::from_secs(2), 4);
        let now = Instant::now();
        for index in 0..3 {
            detector.ingest(ChangeKind::Remove, format!("old-{index}"), now);
        }
        let alert = detector.ingest(ChangeKind::Remove, "new-file".into(), now + Duration::from_secs(3));
        assert!(alert.is_none());
    }

    #[test]
    fn normal_modifications_do_not_alert_below_threshold() {
        let mut detector = Detector::new(Duration::from_secs(10), 8);
        let now = Instant::now();
        let mut alert = None;
        for index in 0..5 {
            alert = detector.ingest(ChangeKind::Modify, format!("doc-{index}"), now);
        }
        assert!(alert.is_none());
    }
}
