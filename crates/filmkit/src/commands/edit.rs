//! `filmkit edit` — compute an EDL from a `words.json` (PRD task-29).

use anyhow::{Context, bail};
use filmkit_core::edit::fillers::FillerSet;
use filmkit_core::edit::{EditOptions, compute_edl};
use filmkit_core::schema::{CutReason, EdlFile, WordsFile};

use crate::cli::EditArgs;

/// Execute `filmkit edit`.
pub fn run(args: EditArgs) -> anyhow::Result<()> {
    let raw = std::fs::read_to_string(&args.words)
        .with_context(|| format!("read {}", args.words.display()))?;
    let words: WordsFile = serde_json::from_str(&raw).context("parse words.json")?;
    if words.schema_version != "1.0" {
        bail!(
            "words.json schema_version {:?} unsupported (expected \"1.0\")",
            words.schema_version
        );
    }
    if words.words.is_empty() {
        bail!("words.json has zero words; nothing to edit");
    }

    let language = args
        .language
        .clone()
        .unwrap_or_else(|| words.language.clone());
    let fillers_override = args
        .fillers_file
        .as_ref()
        .map(|p| {
            let body = std::fs::read_to_string(p).with_context(|| format!("read {}", p.display()));
            body.map(|b| FillerSet::from_preset(&b, args.aggressive))
        })
        .transpose()?;

    let opts = EditOptions {
        silence_threshold_s: args.silence_threshold,
        min_keep_s: args.min_keep,
        min_gap_s: args.min_gap,
        language,
        aggressive: args.aggressive,
        fillers_override,
    };

    let edl = compute_edl(&words, &opts);
    if edl.keep_ranges.is_empty() {
        bail!("edit produced no keep ranges (every word matched a filler or fell below min_keep)");
    }

    if let Some(parent) = args.out.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("create {}", parent.display()))?;
        }
    }
    let json = serde_json::to_string_pretty(&edl).context("serialize edl")?;
    std::fs::write(&args.out, json).with_context(|| format!("write {}", args.out.display()))?;

    if args.report {
        print_report(&edl);
    }
    Ok(())
}

fn print_report(edl: &EdlFile) {
    let kept: f64 = edl
        .keep_ranges
        .iter()
        .map(|r| (r.end_s - r.start_s).max(0.0))
        .sum();
    let total = edl.source_duration_s.max(kept);
    let removed = (total - kept).max(0.0);
    let pct = if total > 0.0 {
        removed / total * 100.0
    } else {
        0.0
    };

    let cuts = edl.cut_ranges.len();
    let fillers = edl
        .cut_ranges
        .iter()
        .filter(|c| matches!(c.reason, CutReason::Filler { .. }))
        .count();
    let silences = edl
        .cut_ranges
        .iter()
        .filter(|c| {
            matches!(
                c.reason,
                CutReason::Silence | CutReason::LeadingSilence | CutReason::TrailingSilence
            )
        })
        .count();

    println!(
        "edl: {kept:.2}s kept · {removed:.2}s removed ({pct:.1}%) · {cuts} cuts ({fillers} filler / {silences} silence)"
    );
}
