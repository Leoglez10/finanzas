//! What agents are doing, so the app can say it: each `finanzas-mcp` process keeps one small file
//! beside the heartbeats with its last call and its latest changes.
use serde::{Deserialize, Serialize};
use std::{path::Path, time::{Duration, SystemTime, UNIX_EPOCH}};

const KEPT: usize = 20;
/// Files of servers that ended long ago are removed.
const OLD: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Change {
    /// Milliseconds since 1970; unique and growing within one server.
    #[serde(default)]
    pub at: u64,
    pub profile: String,
    pub text: String,
    /// Currency units, as the tools give them.
    pub amount: Option<f64>,
    /// Where the app shows it, e.g. `movimientos?ver=12`.
    pub route: String,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Activity { pub agent: Option<String>, pub at: u64, pub changes: Vec<Change> }

pub fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64 }

impl Activity {
    /// Notes a call, and what it changed. Failing to write never stops the call.
    pub fn record(&mut self, dir: &Path, change: Option<Change>) {
        self.at = now_ms().max(self.at + 1);
        if let Some(change) = change {
            self.changes.push(Change { at: self.at, ..change });
            let extra = self.changes.len().saturating_sub(KEPT);
            self.changes.drain(..extra);
        }
        let file = dir.join(format!("activity-{}.json", std::process::id()));
        let temp = file.with_extension("tmp");
        let _ = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&temp, serde_json::to_vec(self)?)).and_then(|()| std::fs::rename(&temp, &file));
    }
}

pub fn activities(dir: &Path) -> Vec<Activity> {
    let Ok(files) = std::fs::read_dir(dir) else { return Vec::new() };
    files.flatten().filter(|f| f.path().extension().is_some_and(|e| e == "json")).filter_map(|f| {
        if f.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().unwrap_or_default() > OLD) { let _ = std::fs::remove_file(f.path()); return None; }
        serde_json::from_slice(&std::fs::read(f.path()).ok()?).ok()
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_and_changes_are_read_back_in_order_and_bounded() {
        let dir = std::env::temp_dir().join(format!("finanzas-activity-{}", std::process::id()));
        assert!(activities(&dir).is_empty());
        let mut a = Activity { agent: Some("Claude".into()), ..Default::default() };
        a.record(&dir, None);
        for i in 0..25 { a.record(&dir, Some(Change { at: 0, profile: "personal".into(), text: format!("Nuevo: {i}"), amount: Some(-1.5), route: "movimientos".into() })); }
        std::fs::write(dir.join("broken.json"), "{").unwrap();
        let read = activities(&dir);
        assert_eq!(read, vec![a]);
        assert_eq!((read[0].changes.len(), read[0].changes[19].text.as_str()), (20, "Nuevo: 24"));
        assert!(read[0].changes.windows(2).all(|w| w[0].at < w[1].at));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
