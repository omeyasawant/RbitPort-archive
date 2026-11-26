//! Compare Victory frame timings by approximate draw workload.
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    LongFrame,
    PeriodicSummary,
}

impl Format {
    fn name(self) -> &'static str {
        match self {
            Self::LongFrame => "long-frame",
            Self::PeriodicSummary => "periodic-summary",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Sample {
    draws: usize,
    milliseconds: f64,
}

#[derive(Debug)]
struct ParsedLog {
    format: Format,
    samples: Vec<Sample>,
}

fn number_before(line: &str, marker: &str) -> Option<usize> {
    let token = line.rsplit_once(marker)?.0.split_whitespace().last()?;
    token.replace(',', "").parse().ok()
}

fn long_frame(line: &str) -> Option<Sample> {
    if !line.contains("long frame ") {
        return None;
    }
    let after = line.split_once(" s:")?.1.trim_start();
    let milliseconds = after.split_whitespace().next()?.parse().ok()?;
    let draws = number_before(line, " draws")?;
    Some(Sample {
        draws,
        milliseconds,
    })
}

fn periodic_summary(line: &str) -> Option<Sample> {
    let after = line.split_once(" fps,")?.1.trim_start();
    let milliseconds = after.split_whitespace().next()?.parse().ok()?;
    let draws = number_before(line, " draws/frame")?;
    Some(Sample {
        draws,
        milliseconds,
    })
}

fn parse_log(text: &str) -> Option<ParsedLog> {
    // Hyphenn diagnostics can include both record types. Individual long-frame
    // samples are more useful, so prefer them over the periodic aggregates.
    let long_frames: Vec<_> = text.lines().filter_map(long_frame).collect();
    if !long_frames.is_empty() {
        return Some(ParsedLog {
            format: Format::LongFrame,
            samples: long_frames,
        });
    }
    let summaries: Vec<_> = text.lines().filter_map(periodic_summary).collect();
    (!summaries.is_empty()).then_some(ParsedLog {
        format: Format::PeriodicSummary,
        samples: summaries,
    })
}

fn buckets(samples: &[Sample], width: usize) -> BTreeMap<usize, Vec<f64>> {
    let mut grouped = BTreeMap::<usize, Vec<f64>>::new();
    for sample in samples {
        grouped
            .entry(sample.draws / width * width)
            .or_default()
            .push(sample.milliseconds);
    }
    grouped
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let middle = sorted.len() / 2;
    if sorted.len() % 2 == 0 {
        (sorted[middle - 1] + sorted[middle]) / 2.0
    } else {
        sorted[middle]
    }
}

fn p90(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let index = (9 * sorted.len()).div_ceil(10).saturating_sub(1);
    sorted[index]
}

fn report(
    baseline: &ParsedLog,
    candidate: &ParsedLog,
    width: usize,
    min_samples: usize,
) -> Result<String> {
    ensure!(
        width > 0 && min_samples > 0,
        "bucket size and minimum samples must be positive"
    );
    ensure!(
        baseline.format == candidate.format,
        "logs use different sample formats; compare logs from the same build type"
    );
    let base = buckets(&baseline.samples, width);
    let cand = buckets(&candidate.samples, width);
    let common: Vec<_> = base
        .keys()
        .filter(|key| cand.contains_key(key))
        .copied()
        .collect();
    if common.is_empty() {
        bail!(
            "no overlapping draw-count bands; use a wider bucket size or capture comparable runs"
        );
    }

    let mut out = format!(
        "sample format: {}\nbaseline samples: {}; candidate samples: {}\ndraw band | base n median p90 ms | candidate n median p90 ms | change\n",
        baseline.format.name(),
        baseline.samples.len(),
        candidate.samples.len()
    );
    for low in common {
        let left = &base[&low];
        let right = &cand[&low];
        let left_median = median(left);
        let right_median = median(right);
        let change = (left_median - right_median) * 100.0 / left_median;
        let quality = if left.len().min(right.len()) < min_samples {
            " low sample"
        } else {
            ""
        };
        out.push_str(&format!(
            "{}-{} | {} {:.1} {:.1} | {} {:.1} {:.1} | {:+.1}%{}\n",
            low,
            low + width - 1,
            left.len(),
            left_median,
            p90(left),
            right.len(),
            right_median,
            p90(right),
            change,
            quality
        ));
    }
    out.push_str("Draw count is only a rough scene-complexity proxy. Repeat runs and compare the same save, view, warm-up state, and sample format.\n");
    out.push_str("Hyphenn long-frame logs contain only slow frames; do not compare them directly with Victory periodic summaries.\n");
    Ok(out)
}

pub fn run(
    baseline_path: &Path,
    candidate_path: &Path,
    width: usize,
    min_samples: usize,
) -> Result<()> {
    let baseline_text = fs::read_to_string(baseline_path)
        .with_context(|| format!("reading {}", baseline_path.display()))?;
    let candidate_text = fs::read_to_string(candidate_path)
        .with_context(|| format!("reading {}", candidate_path.display()))?;
    let baseline = parse_log(&baseline_text).context("no Victory frame samples in baseline log")?;
    let candidate =
        parse_log(&candidate_text).context("no Victory frame samples in candidate log")?;
    print!("{}", report(&baseline, &candidate, width, min_samples)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hyphenn_long_frames_and_prefers_them_over_summaries() {
        let text = "INFO victory_gpu::framelog: long frame 42 at 3.0 s: 321 ms | render thread: x | 12,345 draws |\n\
            INFO victory_gpu::host: 4.0 fps, 250.0 ms/frame (40.0 preparing: copies 1 ms; 170.0 on the GPU; 20.0 copying back), 5000 draws/frame";
        let parsed = parse_log(text).unwrap();
        assert_eq!(parsed.format, Format::LongFrame);
        assert_eq!(
            parsed.samples,
            [Sample {
                draws: 12345,
                milliseconds: 321.0
            }]
        );
    }

    #[test]
    fn parses_victory_periodic_summaries() {
        let parsed = parse_log("INFO victory_gpu::host: 4.0 fps, 250.0 ms/frame (40.0 preparing: copies 1 ms; 170.0 on the GPU; 20.0 copying back), 5000 draws/frame").unwrap();
        assert_eq!(parsed.format, Format::PeriodicSummary);
        assert_eq!(
            parsed.samples,
            [Sample {
                draws: 5000,
                milliseconds: 250.0
            }]
        );
    }

    #[test]
    fn compares_overlapping_draw_bands_and_flags_small_samples() {
        let baseline = parse_log("long frame 1 at 1 s: 400 ms | 5100 draws\nlong frame 2 at 2 s: 420 ms | 5800 draws\nlong frame 3 at 3 s: 390 ms | 6200 draws").unwrap();
        let candidate = parse_log(
            "long frame 1 at 1 s: 300 ms | 5200 draws\nlong frame 2 at 2 s: 310 ms | 6300 draws",
        )
        .unwrap();
        let output = report(&baseline, &candidate, 2000, 3).unwrap();
        assert!(output.contains("4000-5999 | 2 410.0 420.0 | 1 300.0 300.0 | +26.8% low sample"));
        assert!(output.contains("Draw count is only a rough scene-complexity proxy"));
    }

    #[test]
    fn refuses_to_compare_different_sample_formats() {
        let long = parse_log("long frame 1 at 1 s: 300 ms | 5000 draws").unwrap();
        let periodic = parse_log(
            "4.0 fps, 250.0 ms/frame (40.0 preparing: x; 170.0 on the GPU), 5000 draws/frame",
        )
        .unwrap();
        assert!(
            report(&long, &periodic, 1000, 3)
                .unwrap_err()
                .to_string()
                .contains("different sample formats")
        );
    }
}
