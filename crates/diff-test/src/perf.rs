use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf, absolute};
use std::process::Command;

use anyhow::{Context, Error, bail};
use clap::Args;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Args)]
pub struct PerfArgs {
    /// Base checkout, with a compiled rari binary.
    #[arg(long)]
    base_dir: PathBuf,
    /// PR checkout, with a compiled rari binary.
    #[arg(long)]
    pr_dir: PathBuf,
    /// Path of the rari binary, relative to each checkout.
    #[arg(long, default_value = "target/release/rari")]
    rari_bin: PathBuf,
    /// `DEPS_DATA_DIR` for base builds.
    #[arg(long)]
    base_deps: PathBuf,
    /// `DEPS_DATA_DIR` for PR builds.
    #[arg(long)]
    pr_deps: PathBuf,
    /// Directory for build output, timings and logs.
    #[arg(long)]
    scratch: PathBuf,
    /// Timed builds per side.
    #[arg(long, default_value_t = 3, value_parser = clap::value_parser!(u32).range(1..))]
    rounds: u32,
    /// Write the stats as JSON to this path.
    #[arg(short, long)]
    out: PathBuf,
    /// Append the comparison as Markdown to this path.
    #[arg(long)]
    summary: Option<PathBuf>,
}

/// The headline metrics of `rari build --timings`.
#[derive(Deserialize)]
struct Sample {
    wall_seconds: f64,
    cpu_seconds: f64,
    max_rss_bytes: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
struct Stat {
    median: f64,
    min: f64,
    max: f64,
}

impl Stat {
    fn new(values: impl IntoIterator<Item = f64>) -> Self {
        let mut values: Vec<f64> = values.into_iter().collect();
        values.sort_by(f64::total_cmp);
        let mid = values.len() / 2;
        let median = if values.len() % 2 == 1 {
            values[mid]
        } else {
            (values[mid - 1] + values[mid]) / 2.0
        };
        Self {
            median,
            min: values[0],
            max: values[values.len() - 1],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Verdict {
    Regression,
    Improvement,
}

impl Verdict {
    fn as_str(self) -> &'static str {
        match self {
            Verdict::Regression => "regression",
            Verdict::Improvement => "improvement",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
struct Metric {
    base: Stat,
    pr: Stat,
}

impl Metric {
    fn new(base: &[Sample], pr: &[Sample], value: impl Fn(&Sample) -> f64) -> Self {
        Self {
            base: Stat::new(base.iter().map(&value)),
            pr: Stat::new(pr.iter().map(&value)),
        }
    }

    fn delta_percent(&self) -> f64 {
        if self.base.median > 0.0 {
            (self.pr.median - self.base.median) / self.base.median * 100.0
        } else {
            0.0
        }
    }

    /// Significant: the median changes by the threshold and the ranges do not overlap.
    fn verdict(&self, unit: Unit) -> Option<Verdict> {
        let delta = self.delta_percent();
        if delta >= unit.threshold_percent() && self.pr.min > self.base.max {
            Some(Verdict::Regression)
        } else if delta <= -unit.threshold_percent() && self.pr.max < self.base.min {
            Some(Verdict::Improvement)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy)]
enum Unit {
    Seconds,
    Bytes,
}

impl Unit {
    /// Minimum median change, in percent, to count as significant.
    /// Keep in sync with `METRICS` in `pr-diff-companion.yml`.
    fn threshold_percent(self) -> f64 {
        match self {
            Unit::Seconds => 5.0,
            // Peak RSS of a parallel build varies more between runs than its timings.
            Unit::Bytes => 10.0,
        }
    }

    fn fmt(self, value: f64) -> String {
        match self {
            Unit::Seconds => format!("{value:.2}s"),
            Unit::Bytes => format!("{:.2} MiB", value / 1024.0 / 1024.0),
        }
    }
}

struct PerfStats {
    rounds: u32,
    wall_seconds: Metric,
    cpu_seconds: Metric,
    max_rss_bytes: Metric,
}

impl PerfStats {
    fn new(base: &[Sample], pr: &[Sample]) -> Self {
        Self {
            rounds: base.len() as u32,
            wall_seconds: Metric::new(base, pr, |s| s.wall_seconds),
            cpu_seconds: Metric::new(base, pr, |s| s.cpu_seconds),
            max_rss_bytes: Metric::new(base, pr, |s| s.max_rss_bytes),
        }
    }

    /// The companion workflow validates this shape, so keep both in sync.
    fn to_json(&self) -> Value {
        json!({
            "rounds": self.rounds,
            "wall_seconds": self.wall_seconds,
            "cpu_seconds": self.cpu_seconds,
            "max_rss_bytes": self.max_rss_bytes,
        })
    }

    fn rows(&self) -> [(&'static str, Unit, Metric); 3] {
        [
            ("Wall time", Unit::Seconds, self.wall_seconds),
            ("CPU time (user + sys)", Unit::Seconds, self.cpu_seconds),
            ("Peak RSS", Unit::Bytes, self.max_rss_bytes),
        ]
    }

    fn to_markdown(&self) -> String {
        let rows = self.rows();
        let mut out = format!(
            "## Build performance\n\n\
             Median of {} interleaved rounds per side (`rari --skip-updates build`, warm caches, shared runner).\n\n\
             | Metric | Base | PR | Delta | Base range | PR range | Significant |\n\
             | --- | ---: | ---: | ---: | ---: | ---: | --- |\n",
            self.rounds
        );
        for (name, unit, metric) in &rows {
            let range = |stat: Stat| format!("{} - {}", unit.fmt(stat.min), unit.fmt(stat.max));
            writeln!(
                out,
                "| {name} | {} | {} | {:+.2}% | {} | {} | {} |",
                unit.fmt(metric.base.median),
                unit.fmt(metric.pr.median),
                metric.delta_percent(),
                range(metric.base),
                range(metric.pr),
                metric
                    .verdict(*unit)
                    .map(Verdict::as_str)
                    .unwrap_or_default(),
            )
            .unwrap();
        }
        let names = |verdict| {
            rows.iter()
                .filter(|(_, unit, metric)| metric.verdict(*unit) == Some(verdict))
                .map(|(name, _, _)| *name)
                .collect::<Vec<_>>()
                .join(", ")
        };
        let changes: Vec<String> = [
            ("Regressed", names(Verdict::Regression)),
            ("Improved", names(Verdict::Improvement)),
        ]
        .into_iter()
        .filter(|(_, names)| !names.is_empty())
        .map(|(label, names)| format!("{label}: {names}."))
        .collect();
        let conclusion = if changes.is_empty() {
            "No significant change.".to_string()
        } else {
            changes.join(" ")
        };
        write!(
            out,
            "\n{conclusion}\n\n\
             Significant means a median change of at least {}% ({}% for peak RSS) with non-overlapping base and PR ranges.\n",
            Unit::Seconds.threshold_percent(),
            Unit::Bytes.threshold_percent(),
        )
        .unwrap();
        out
    }
}

struct Side<'a> {
    name: &'static str,
    dir: &'a Path,
    bin: &'a Path,
    deps: &'a Path,
}

fn timed_build(side: &Side, round: u32, scratch: &Path) -> Result<Sample, Error> {
    let out_root = scratch.join("out");
    let timings = scratch.join(format!("{}-{round}.json", side.name));
    let log_path = scratch.join(format!("{}-{round}.log", side.name));
    println!("Round {round}: building {}", side.name);

    let log = File::create(&log_path)?;
    let status = Command::new(side.dir.join(side.bin))
        .args(["--skip-updates", "build", "--timings"])
        .arg(&timings)
        .current_dir(side.dir)
        .env("BUILD_OUT_ROOT", &out_root)
        .env("DEPS_DATA_DIR", side.deps)
        .stdout(log.try_clone()?)
        .stderr(log)
        .status()
        .with_context(|| format!("failed to run rari in {}", side.dir.display()))?;
    // Every run starts without output, and the output must not fill the disk.
    let _ = fs::remove_dir_all(&out_root);
    if !status.success() {
        let log = fs::read_to_string(&log_path).unwrap_or_default();
        let tail: Vec<&str> = log.lines().rev().take(20).collect();
        bail!(
            "timed build failed ({}, round {round}, {status}):\n{}",
            side.name,
            tail.into_iter().rev().collect::<Vec<_>>().join("\n")
        );
    }
    serde_json::from_slice(&fs::read(&timings)?)
        .with_context(|| format!("invalid timings in {}", timings.display()))
}

pub fn run(args: &PerfArgs) -> Result<(), Error> {
    fs::create_dir_all(&args.scratch)?;
    let scratch = absolute(&args.scratch)?;
    let (base_dir, base_deps) = (absolute(&args.base_dir)?, absolute(&args.base_deps)?);
    let (pr_dir, pr_deps) = (absolute(&args.pr_dir)?, absolute(&args.pr_deps)?);
    let base_side = Side {
        name: "base",
        dir: &base_dir,
        bin: &args.rari_bin,
        deps: &base_deps,
    };
    let pr_side = Side {
        name: "pr",
        dir: &pr_dir,
        bin: &args.rari_bin,
        deps: &pr_deps,
    };

    let (mut base, mut pr) = (Vec::new(), Vec::new());
    for round in 1..=args.rounds {
        // Alternate which side goes first, so drift on the runner affects both alike.
        if round % 2 == 1 {
            base.push(timed_build(&base_side, round, &scratch)?);
            pr.push(timed_build(&pr_side, round, &scratch)?);
        } else {
            pr.push(timed_build(&pr_side, round, &scratch)?);
            base.push(timed_build(&base_side, round, &scratch)?);
        }
    }

    let stats = PerfStats::new(&base, &pr);
    fs::write(&args.out, serde_json::to_vec_pretty(&stats.to_json())?)?;
    println!("Wrote {}", args.out.display());
    if let Some(summary) = &args.summary {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(summary)?
            .write_all(stats.to_markdown().as_bytes())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stat(min: f64, median: f64, max: f64) -> Stat {
        Stat { median, min, max }
    }

    fn sample(wall: f64) -> Sample {
        Sample {
            wall_seconds: wall,
            cpu_seconds: wall * 4.0,
            max_rss_bytes: 1024.0 * 1024.0 * 512.0,
        }
    }

    #[test]
    fn stat_takes_median_min_max() {
        struct Case {
            name: &'static str,
            values: &'static [f64],
            expected: Stat,
        }

        let cases = [
            Case {
                name: "single value",
                values: &[2.0],
                expected: stat(2.0, 2.0, 2.0),
            },
            Case {
                name: "odd count, unsorted",
                values: &[3.0, 1.0, 2.0],
                expected: stat(1.0, 2.0, 3.0),
            },
            Case {
                name: "even count averages the middle",
                values: &[4.0, 1.0, 2.0, 3.0],
                expected: stat(1.0, 2.5, 4.0),
            },
        ];

        for case in cases {
            assert_eq!(
                Stat::new(case.values.iter().copied()),
                case.expected,
                "{}",
                case.name
            );
        }
    }

    #[test]
    fn verdict_requires_threshold_and_disjoint_ranges() {
        struct Case {
            name: &'static str,
            unit: Unit,
            base: Stat,
            pr: Stat,
            expected: Option<Verdict>,
        }

        let cases = [
            Case {
                name: "slower with disjoint ranges",
                unit: Unit::Seconds,
                base: stat(9.0, 10.0, 11.0),
                pr: stat(11.5, 12.0, 13.0),
                expected: Some(Verdict::Regression),
            },
            Case {
                name: "faster with disjoint ranges",
                unit: Unit::Seconds,
                base: stat(9.0, 10.0, 11.0),
                pr: stat(7.0, 8.0, 8.5),
                expected: Some(Verdict::Improvement),
            },
            Case {
                name: "slower with overlapping ranges",
                unit: Unit::Seconds,
                base: stat(9.0, 10.0, 11.0),
                pr: stat(10.5, 12.0, 13.0),
                expected: None,
            },
            Case {
                name: "faster with overlapping ranges",
                unit: Unit::Seconds,
                base: stat(9.0, 10.0, 11.0),
                pr: stat(7.0, 8.0, 9.5),
                expected: None,
            },
            Case {
                name: "disjoint ranges below the threshold",
                unit: Unit::Seconds,
                base: stat(10.0, 10.0, 10.0),
                pr: stat(10.4, 10.4, 10.4),
                expected: None,
            },
            Case {
                name: "bytes below their higher threshold",
                unit: Unit::Bytes,
                base: stat(100.0, 100.0, 100.0),
                pr: stat(108.0, 108.0, 108.0),
                expected: None,
            },
            Case {
                name: "bytes above their higher threshold",
                unit: Unit::Bytes,
                base: stat(100.0, 100.0, 100.0),
                pr: stat(88.0, 88.0, 88.0),
                expected: Some(Verdict::Improvement),
            },
            Case {
                name: "zero base median",
                unit: Unit::Seconds,
                base: stat(0.0, 0.0, 0.0),
                pr: stat(1.0, 1.0, 1.0),
                expected: None,
            },
        ];

        for case in cases {
            let metric = Metric {
                base: case.base,
                pr: case.pr,
            };
            assert_eq!(metric.verdict(case.unit), case.expected, "{}", case.name);
        }
    }

    #[test]
    fn sample_ignores_phases() {
        let sample: Sample = serde_json::from_value(json!({
            "wall_seconds": 6.0,
            "cpu_seconds": 12.5,
            "max_rss_bytes": 2048,
            "phases": {"read_docs": {"seconds": 1.5, "count": 3}},
        }))
        .unwrap();
        assert_eq!(sample.wall_seconds, 6.0);
        assert_eq!(sample.max_rss_bytes, 2048.0);
    }

    #[test]
    fn json_has_shape_read_by_companion_workflow() {
        let base = [10.0, 10.2, 9.8].map(sample);
        let pr = [12.0, 12.2, 11.8].map(sample);
        let rss = 1024.0 * 1024.0 * 512.0;
        let rss = json!({"median": rss, "min": rss, "max": rss});
        assert_eq!(
            PerfStats::new(&base, &pr).to_json(),
            json!({
                "rounds": 3,
                "wall_seconds": {
                    "base": {"median": 10.0, "min": 9.8, "max": 10.2},
                    "pr": {"median": 12.0, "min": 11.8, "max": 12.2},
                },
                "cpu_seconds": {
                    "base": {"median": 40.0, "min": 9.8 * 4.0, "max": 10.2 * 4.0},
                    "pr": {"median": 48.0, "min": 11.8 * 4.0, "max": 12.2 * 4.0},
                },
                "max_rss_bytes": {"base": rss, "pr": rss},
            })
        );
    }

    #[test]
    fn markdown_reports_significant_changes() {
        let base = [10.0, 10.2, 9.8].map(sample);
        let pr = [12.0, 12.2, 11.8].map(sample);
        let markdown = PerfStats::new(&base, &pr).to_markdown();
        for expected in [
            "Median of 3 interleaved rounds per side",
            "| Wall time | 10.00s | 12.00s | +20.00% | 9.80s - 10.20s | 11.80s - 12.20s | regression |",
            "| Peak RSS | 512.00 MiB | 512.00 MiB | +0.00% | 512.00 MiB - 512.00 MiB | 512.00 MiB - 512.00 MiB |  |",
            "Regressed: Wall time, CPU time (user + sys).",
            "at least 5% (10% for peak RSS)",
        ] {
            assert!(
                markdown.contains(expected),
                "missing {expected:?} in:\n{markdown}"
            );
        }
    }
}
