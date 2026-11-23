use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::{Context, Error};
use serde_json::{Map, Value, json};

/// Collects build phase durations for `rari build --timings`.
pub struct Timings {
    start: Instant,
    phases: Vec<Phase>,
}

struct Phase {
    name: &'static str,
    elapsed: Duration,
    count: Option<usize>,
}

impl Timings {
    pub fn start() -> Self {
        Self {
            start: Instant::now(),
            phases: Vec::new(),
        }
    }

    /// Records the time since `start` and the item count as phase `name`, and returns the time.
    pub fn record(&mut self, name: &'static str, start: Instant, count: Option<usize>) -> Duration {
        let elapsed = start.elapsed();
        self.phases.push(Phase {
            name,
            elapsed,
            count,
        });
        elapsed
    }

    fn to_json(&self, wall: Duration, usage: Option<ResourceUsage>) -> Value {
        let phases: Map<String, Value> = self
            .phases
            .iter()
            .map(|phase| {
                let value = json!({
                    "seconds": phase.elapsed.as_secs_f64(),
                    "count": phase.count,
                });
                (phase.name.to_string(), value)
            })
            .collect();
        json!({
            "wall_seconds": wall.as_secs_f64(),
            "cpu_seconds": usage.map(|u| u.cpu_seconds),
            "max_rss_bytes": usage.map(|u| u.max_rss_bytes),
            "phases": phases,
        })
    }

    pub fn write(&self, path: &Path) -> Result<(), Error> {
        let value = self.to_json(self.start.elapsed(), resource_usage());
        (|| -> Result<(), Error> {
            let mut writer = BufWriter::new(File::create(path)?);
            serde_json::to_writer_pretty(&mut writer, &value)?;
            writer.flush()?;
            Ok(())
        })()
        .with_context(|| format!("failed to write timings to {}", path.display()))
    }
}

// Only constructed on Unix.
#[cfg_attr(not(unix), allow(dead_code))]
#[derive(Clone, Copy)]
struct ResourceUsage {
    cpu_seconds: f64,
    max_rss_bytes: u64,
}

#[cfg(unix)]
fn resource_usage() -> Option<ResourceUsage> {
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::uninit();
    // SAFETY: `getrusage` initializes the struct when it returns 0.
    let usage = unsafe {
        if libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) != 0 {
            return None;
        }
        usage.assume_init()
    };
    let secs = |tv: libc::timeval| tv.tv_sec as f64 + tv.tv_usec as f64 / 1e6;
    // `ru_maxrss` is in bytes on macOS and in kilobytes elsewhere.
    let unit = if cfg!(target_vendor = "apple") {
        1
    } else {
        1024
    };
    Some(ResourceUsage {
        cpu_seconds: secs(usage.ru_utime) + secs(usage.ru_stime),
        max_rss_bytes: usage.ru_maxrss as u64 * unit,
    })
}

#[cfg(not(unix))]
fn resource_usage() -> Option<ResourceUsage> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_phases_in_recorded_order() {
        let timings = Timings {
            start: Instant::now(),
            phases: vec![
                Phase {
                    name: "update_deps",
                    elapsed: Duration::from_secs(4),
                    count: None,
                },
                Phase {
                    name: "read_docs",
                    elapsed: Duration::from_millis(1500),
                    count: Some(3),
                },
            ],
        };
        let usage = ResourceUsage {
            cpu_seconds: 12.5,
            max_rss_bytes: 2048,
        };
        assert_eq!(
            serde_json::to_string(&timings.to_json(Duration::from_secs(6), Some(usage))).unwrap(),
            r#"{"wall_seconds":6.0,"cpu_seconds":12.5,"max_rss_bytes":2048,"phases":{"update_deps":{"seconds":4.0,"count":null},"read_docs":{"seconds":1.5,"count":3}}}"#
        );
    }

    #[test]
    fn write_error_names_path() {
        let path = Path::new("/nonexistent-dir/timings.json");
        let err = Timings::start().write(path).unwrap_err();
        assert!(err.to_string().contains("/nonexistent-dir/timings.json"));
    }

    #[cfg(unix)]
    #[test]
    fn reads_resource_usage() {
        let usage = resource_usage().expect("getrusage failed");
        // Below 1 MiB would mean the `ru_maxrss` unit is wrong.
        assert!(usage.max_rss_bytes > 1024 * 1024);
        assert!(usage.cpu_seconds >= 0.0);
    }

    #[test]
    fn serializes_missing_resource_usage_as_null() {
        let value = Timings::start().to_json(Duration::ZERO, None);
        assert_eq!(value["cpu_seconds"], Value::Null);
        assert_eq!(value["max_rss_bytes"], Value::Null);
    }
}
