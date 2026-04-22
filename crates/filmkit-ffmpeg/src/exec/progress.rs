//! Parser for FFmpeg stderr progress lines.
//!
//! FFmpeg emits lines like:
//!
//! ```text
//! frame=  210 fps= 25 q=28.0 size=    1024kB time=00:00:07.00 bitrate=1199.0kbits/s speed=0.833x
//! ```
//!
//! This module converts those into structured [`ProgressTick`] values.

/// A single progress update parsed from an ffmpeg stderr line.
#[derive(Debug, Clone)]
pub struct ProgressTick {
    /// Current encoding fps, if present.
    pub fps: Option<u32>,
    /// Current output time in seconds, if present.
    pub time_s: Option<f64>,
}

/// Parses an ffmpeg stderr line into a [`ProgressTick`], or returns `None` if
/// the line does not contain progress info.
#[must_use]
pub fn parse_line(line: &str) -> Option<ProgressTick> {
    if !line.contains("time=") {
        return None;
    }
    let fps = extract_kv(line, "fps=").and_then(|s| s.trim().parse::<f64>().ok());
    let time_s = extract_kv(line, "time=").and_then(|s| parse_ts(s.trim()));
    Some(ProgressTick {
        fps: fps.map(|f| f.round() as u32),
        time_s,
    })
}

fn extract_kv<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let idx = line.find(key)?;
    let rest = &line[idx + key.len()..];
    // FFmpeg emits e.g. `fps= 25` with leading space after `=`.
    let rest = rest.trim_start();
    let end = rest.find(|c: char| c.is_whitespace()).unwrap_or(rest.len());
    Some(&rest[..end])
}

fn parse_ts(ts: &str) -> Option<f64> {
    let parts: Vec<&str> = ts.split(':').collect();
    match parts.as_slice() {
        [h, m, s] => {
            let h: f64 = h.parse().ok()?;
            let m: f64 = m.parse().ok()?;
            let s: f64 = s.parse().ok()?;
            Some(h * 3600.0 + m * 60.0 + s)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_progress_line() {
        let line = "frame=  210 fps= 25 q=28.0 size=    1024kB time=00:00:07.00 bitrate=1199.0kbits/s speed=0.833x";
        let tick = parse_line(line).unwrap();
        assert_eq!(tick.fps, Some(25));
        assert_eq!(tick.time_s, Some(7.0));
    }

    #[test]
    fn ignores_non_progress_lines() {
        assert!(parse_line("ffmpeg version 6.0").is_none());
        assert!(parse_line("").is_none());
    }

    #[test]
    fn parses_subsecond_time() {
        let line = "frame=30 fps=30 time=00:00:01.50";
        let tick = parse_line(line).unwrap();
        assert_eq!(tick.time_s, Some(1.5));
    }
}
