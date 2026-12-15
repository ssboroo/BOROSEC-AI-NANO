use anyhow::{Context, Result};
use clap::Args;
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::Serialize;
use std::{
    collections::VecDeque,
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};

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
pub enum Risk { Elevated }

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
    alerted_for_burst: bool,
}

impl Detector {
    fn new(window: Duration, threshold: usize) -> Self {
        Self {
            events: VecDeque::new(),
            window,
            threshold: threshold.max(1),
            alerted_for_burst: false,
        }
    }

    fn ingest(&mut self, kind: ChangeKind, path: String, now: Instant) -> Option<BehaviorAlert> {
        if kind == ChangeKind::Other { return None; }
        self.events.push_back(TimedChange { at: now, kind, path });
        while self.events.front().is_some_and(|event| now.duration_since(event.at) > self.window) {
            self.events.pop_front();
        }
        if self.events.is_empty() {
            self.alerted_for_burst = false;
        }
        let unique_paths = self.events.iter().map(|event| event.path.as_str())
            .collect::<std::collections::HashSet<_>>().len();
        let destructive_events = self.events.iter()
            .filter(|event| matches!(event.kind, ChangeKind::Remove | ChangeKind::Rename)).count();
        let count = self.events.len();
        if !self.alerted_for_burst && count >= self.threshold
            && unique_paths >= (self.threshold / 2).max(2)
            && destructive_events * 3 >= count {
            self.alerted_for_burst = true;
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

fn monitor_loop(path: PathBuf, threshold: usize, window_seconds: u64, shutdown: Option<Receiver<()>>, alert_log: Option<PathBuf>) -> Result<()> {
    anyhow::ensure!(path.is_dir(), "monitor target must be an existing directory: {}", path.display());
    anyhow::ensure!(threshold >= 4, "threshold must be at least 4");
    anyhow::ensure!(window_seconds > 0, "window_seconds must be positive");
    let (tx, rx) = mpsc::channel();
    let mut watcher: RecommendedWatcher = Watcher::new(tx, Config::default())
        .context("create filesystem watcher")?;
    watcher.watch(&path, RecursiveMode::Recursive)
        .with_context(|| format!("watch {}", path.display()))?;
    let mut detector = Detector::new(Duration::from_secs(window_seconds), threshold);
    let mut alert_writer = if let Some(log_path) = alert_log {
        if let Some(parent) = log_path.parent() { std::fs::create_dir_all(parent)?; }
        Some(OpenOptions::new().create(true).append(true).open(log_path)?)
    } else { None };
    loop {
        if let Some(stop) = shutdown.as_ref() {
            match stop.try_recv() {
                Ok(()) | Err(mpsc::TryRecvError::Disconnected) => break,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        match rx.recv_timeout(Duration::from_millis(250)) {
            Ok(Ok(event)) => {
                let kind = classify(&event);
                for changed_path in event.paths {
                    if let Some(alert) = detector.ingest(kind, changed_path.display().to_string(), Instant::now()) {
                        let line = serde_json::to_string(&alert)?;
                        if let Some(writer) = alert_writer.as_mut() {
                            writeln!(writer, "{line}")?;
                            writer.flush()?;
                        } else {
                            println!("{line}");
                        }
                    }
                }
            }
            Ok(Err(error)) => eprintln!("filesystem telemetry error: {error}"),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => anyhow::bail!("filesystem watcher disconnected"),
        }
    }
    Ok(())
}

pub fn run(args: MonitorArgs) -> Result<()> {
    println!("BOROSEC ransomware behavior monitor started: {}", args.path.display());
    println!("Alert-only heuristic; Ctrl+C to stop. No automatic process termination or file action.");
    monitor_loop(args.path, args.threshold, args.window_seconds, None, None)
}

/// Service entry point. The watched directory is provisioned under ProgramData by the service.
pub fn run_service_monitor(path: PathBuf, shutdown: Receiver<()>) -> Result<()> {
    let log_path = path.parent().unwrap_or(&path).join("Logs").join("behavior-alerts.jsonl");
    monitor_loop(path, 30, 10, Some(shutdown), Some(log_path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, sync::mpsc, thread, time::{SystemTime, UNIX_EPOCH}};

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
        // A sustained burst emits one alert instead of flooding the audit log.
        assert!(detector.ingest(ChangeKind::Remove, "extra-file".into(), now).is_none());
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

    #[test]
    fn service_monitor_exits_cleanly_when_stop_is_requested() {
        let dir = std::env::temp_dir().join(format!("borosec-service-watch-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir_all(&dir).unwrap();
        let (tx, rx) = mpsc::channel();
        let watched = dir.clone();
        let worker = thread::spawn(move || run_service_monitor(watched, rx));
        thread::sleep(Duration::from_millis(150));
        tx.send(()).unwrap();
        assert!(worker.join().unwrap().is_ok());
        fs::remove_dir_all(dir).unwrap();
    }
}
