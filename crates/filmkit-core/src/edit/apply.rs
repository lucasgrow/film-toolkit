//! Materialize an [`EdlFile`] onto a [`Project`] by replacing one
//! [`ClipLayer`] with N [`ClipLayer`]s — one per [`KeepRange`].
//!
//! Pure transformation: takes a `&Project + &EdlFile`, returns a new owned
//! `Project`. No I/O. The CLI layer wraps this with file load/save plumbing.
//!
//! ## What gets transformed
//!
//! - The single target [`ClipLayer`] is removed and replaced **in place**
//!   (same track, same position) by N new clips, one per `keep_range`.
//! - Each new clip carries `src_in = keep.start_s`, `src_out = keep.end_s`.
//! - Each new clip's `in_time` is packed sequentially from the original
//!   clip's `in_time`, so the canvas timeline stays continuous.
//! - `transform`, `mask`, `motion` are copied verbatim into every new clip.
//! - `in_transition` is preserved only on the **first** new clip.
//! - `out_transition` is preserved only on the **last** new clip.
//! - The new clip ids follow `<original-id>__keep-{N}`. If the original had
//!   no id, the prefix is the original-id-or-`clip` literal.
//! - `canvas.duration` is bumped to `max(canvas.duration, last_new_clip.out)`
//!   so the trimmed material fits.
//!
//! ## What does NOT get transformed
//!
//! - Other layers (text, audio, captions) are untouched. They stay aligned
//!   to the **original** timeline; the user must resync manually.
//! - Other clips on the same or other tracks are untouched.

use crate::schema::{ClipLayer, EdlFile, Layer, Project};

/// Tunables for [`apply_edl`].
#[derive(Debug, Clone, Default)]
pub struct ApplyOptions {
    /// Restrict the search for the target clip to a specific track id.
    pub track: Option<String>,
    /// Identify the target clip by id. Required if more than one
    /// [`ClipLayer`] is found in the search scope.
    pub clip_id: Option<String>,
    /// Promote a `source_path` mismatch from a logged warning to a hard error.
    pub strict_source: bool,
}

/// Errors produced by [`apply_edl`].
#[derive(Debug, thiserror::Error)]
pub enum ApplyError {
    /// `--clip-id` was provided but no clip in the project carries that id.
    #[error("clip with id {0:?} not found in project")]
    ClipNotFound(String),
    /// More than one [`ClipLayer`] is in scope and the caller did not narrow
    /// the search via `track` or `clip_id`.
    #[error("project has more than one ClipLayer; pass --clip-id ID (or --track) to disambiguate")]
    AmbiguousClip,
    /// The target clip already carries `src_in` or `src_out`. Mixing trims is
    /// ambiguous — re-run `filmkit edit` against the already-trimmed source
    /// or revert the clip first.
    #[error("target clip {0:?} already has src_in/src_out set; refusing to compound trims")]
    AlreadyTrimmed(String),
    /// EDL `source_path` does not match the clip `src` and `strict_source`
    /// was on.
    #[error("EDL source_path ({edl:?}) does not match clip src ({clip:?})")]
    SourceMismatch {
        /// EDL-side source path.
        edl: String,
        /// Project-clip-side source path.
        clip: String,
    },
    /// EDL has zero `keep_ranges` — nothing to apply.
    #[error("EDL has zero keep_ranges; nothing to apply")]
    EmptyEdl,
}

/// Outcome of an apply call. The [`Project`] is owned and ready to write.
#[derive(Debug)]
pub struct ApplyOutcome {
    /// Mutated project.
    pub project: Project,
    /// Track id where the target clip lived.
    pub track_id: String,
    /// Number of `KeepRange`s materialized.
    pub clip_count: usize,
    /// Non-fatal warnings (e.g. `source_path` mismatch when `strict_source` is off).
    pub warnings: Vec<String>,
}

/// Materialize `edl` onto `project`, returning a new `Project`.
///
/// See module docs for the full transformation rules.
pub fn apply_edl(
    project: &Project,
    edl: &EdlFile,
    opts: &ApplyOptions,
) -> Result<ApplyOutcome, ApplyError> {
    if edl.keep_ranges.is_empty() {
        return Err(ApplyError::EmptyEdl);
    }

    let (track_idx, layer_idx) = locate_target(project, opts)?;
    let mut new_project = project.clone();
    let track_id = new_project.tracks[track_idx].id.clone();
    let original = match &new_project.tracks[track_idx].layers[layer_idx] {
        Layer::Clip(c) => c.clone(),
        _ => unreachable!("locate_target only returns clip indices"),
    };

    if original.src_in.is_some() || original.src_out.is_some() {
        return Err(ApplyError::AlreadyTrimmed(
            original.id.clone().unwrap_or_else(|| "<unnamed>".into()),
        ));
    }

    let mut warnings = Vec::new();
    let edl_src = edl.source_path.to_string_lossy().to_string();
    let clip_src = original.src.to_string_lossy().to_string();
    if edl_src != clip_src {
        if opts.strict_source {
            return Err(ApplyError::SourceMismatch {
                edl: edl_src,
                clip: clip_src,
            });
        }
        warnings.push(format!(
            "EDL source_path ({edl_src:?}) differs from clip src ({clip_src:?}); applying anyway"
        ));
    }

    let id_prefix = original
        .id
        .clone()
        .unwrap_or_else(|| format!("clip-{layer_idx}"));
    let new_clips = build_new_clips(&original, edl, &id_prefix);
    let last_out = new_clips
        .last()
        .map(|c| c.out)
        .expect("non-empty edl checked above");

    // Splice the new clips into the track in place of the original.
    let layers = &mut new_project.tracks[track_idx].layers;
    layers.remove(layer_idx);
    for (i, clip) in new_clips.iter().enumerate() {
        layers.insert(layer_idx + i, Layer::Clip(clip.clone()));
    }

    // Bump canvas.duration if the trimmed material extends past it.
    if last_out > new_project.canvas.duration {
        new_project.canvas.duration = last_out;
    }

    Ok(ApplyOutcome {
        project: new_project,
        track_id,
        clip_count: new_clips.len(),
        warnings,
    })
}

/// Find the target `(track_idx, layer_idx)` for `clip_id` / `track` filters.
fn locate_target(project: &Project, opts: &ApplyOptions) -> Result<(usize, usize), ApplyError> {
    let mut matches: Vec<(usize, usize)> = Vec::new();
    for (ti, track) in project.tracks.iter().enumerate() {
        if let Some(want) = opts.track.as_deref() {
            if track.id != want {
                continue;
            }
        }
        for (li, layer) in track.layers.iter().enumerate() {
            if let Layer::Clip(c) = layer {
                if let Some(want_id) = opts.clip_id.as_deref() {
                    if c.id.as_deref() == Some(want_id) {
                        matches.push((ti, li));
                    }
                } else {
                    matches.push((ti, li));
                }
            }
        }
    }

    match (opts.clip_id.as_ref(), matches.len()) {
        (Some(id), 0) => Err(ApplyError::ClipNotFound(id.clone())),
        (None, 0) => Err(ApplyError::ClipNotFound("<any>".into())),
        (_, 1) => Ok(matches[0]),
        _ => Err(ApplyError::AmbiguousClip),
    }
}

/// Build the new ClipLayers for each KeepRange. Pure helper.
fn build_new_clips(original: &ClipLayer, edl: &EdlFile, id_prefix: &str) -> Vec<ClipLayer> {
    let mut clips: Vec<ClipLayer> = Vec::with_capacity(edl.keep_ranges.len());
    let mut cursor = original.in_time;
    let last_idx = edl.keep_ranges.len() - 1;
    for (i, kr) in edl.keep_ranges.iter().enumerate() {
        let dur = (kr.end_s - kr.start_s).max(0.0);
        let in_time = cursor;
        let out = in_time + dur;
        let mut new_clip = ClipLayer {
            id: Some(format!("{id_prefix}__keep-{i}")),
            src: original.src.clone(),
            in_time,
            out,
            src_in: Some(kr.start_s),
            src_out: Some(kr.end_s),
            transform: original.transform.clone(),
            mask: original.mask.clone(),
            motion: original.motion.clone(),
            in_transition: None,
            out_transition: None,
        };
        if i == 0 {
            new_clip.in_transition = original.in_transition.clone();
        }
        if i == last_idx {
            new_clip.out_transition = original.out_transition.clone();
        }
        clips.push(new_clip);
        cursor = out;
    }
    clips
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{Canvas, KeepRange, Mask, Motion, Track, TrackKind, Transform, Transition};
    use std::path::PathBuf;

    fn make_clip(id: &str, src: &str, in_time: f64, out: f64) -> ClipLayer {
        ClipLayer {
            id: Some(id.into()),
            src: PathBuf::from(src),
            in_time,
            out,
            src_in: None,
            src_out: None,
            transform: Transform::default(),
            mask: None,
            motion: None,
            in_transition: None,
            out_transition: None,
        }
    }

    fn make_project_with_clip(clip: ClipLayer) -> Project {
        Project {
            schema_version: "1.0".into(),
            name: "test".into(),
            canvas: Canvas {
                width: 1080,
                height: 1920,
                fps: 30,
                duration: 10.0,
                background: "#000000".into(),
            },
            tracks: vec![Track {
                id: "main".into(),
                kind: TrackKind::Video,
                layers: vec![Layer::Clip(clip)],
            }],
            assets: Default::default(),
            metadata: Default::default(),
        }
    }

    fn make_edl(source: &str, ranges: &[(f64, f64)], duration: f64) -> EdlFile {
        EdlFile {
            schema_version: "1.0".into(),
            source_path: PathBuf::from(source),
            source_duration_s: duration,
            keep_ranges: ranges
                .iter()
                .map(|&(s, e)| KeepRange {
                    start_s: s,
                    end_s: e,
                })
                .collect(),
            cut_ranges: vec![],
        }
    }

    #[test]
    fn three_keeps_become_three_clips_packed() {
        let project = make_project_with_clip(make_clip("intro", "raw.mp4", 0.0, 50.0));
        let edl = make_edl("raw.mp4", &[(1.0, 5.0), (10.0, 20.0), (30.0, 35.0)], 50.0);
        let outcome = apply_edl(&project, &edl, &ApplyOptions::default()).unwrap();
        let layers = &outcome.project.tracks[0].layers;
        assert_eq!(layers.len(), 3);
        assert_eq!(outcome.clip_count, 3);

        let clips: Vec<&ClipLayer> = layers
            .iter()
            .map(|l| match l {
                Layer::Clip(c) => c,
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(clips[0].in_time, 0.0);
        assert_eq!(clips[0].out, 4.0);
        assert_eq!(clips[0].src_in, Some(1.0));
        assert_eq!(clips[0].src_out, Some(5.0));

        assert_eq!(clips[1].in_time, 4.0);
        assert_eq!(clips[1].out, 14.0);
        assert_eq!(clips[1].src_in, Some(10.0));
        assert_eq!(clips[1].src_out, Some(20.0));

        assert_eq!(clips[2].in_time, 14.0);
        assert_eq!(clips[2].out, 19.0);
        assert_eq!(clips[2].src_in, Some(30.0));
        assert_eq!(clips[2].src_out, Some(35.0));

        assert_eq!(clips[0].id.as_deref(), Some("intro__keep-0"));
        assert_eq!(clips[1].id.as_deref(), Some("intro__keep-1"));
        assert_eq!(clips[2].id.as_deref(), Some("intro__keep-2"));
    }

    #[test]
    fn single_keep_still_produces_a_new_clip() {
        let project = make_project_with_clip(make_clip("intro", "raw.mp4", 2.0, 50.0));
        let edl = make_edl("raw.mp4", &[(1.0, 6.0)], 50.0);
        let outcome = apply_edl(&project, &edl, &ApplyOptions::default()).unwrap();
        let clip = match &outcome.project.tracks[0].layers[0] {
            Layer::Clip(c) => c,
            _ => unreachable!(),
        };
        assert_eq!(clip.in_time, 2.0);
        assert_eq!(clip.out, 7.0);
        assert_eq!(clip.src_in, Some(1.0));
        assert_eq!(clip.src_out, Some(6.0));
    }

    #[test]
    fn transitions_only_on_edges() {
        let mut clip = make_clip("intro", "raw.mp4", 0.0, 50.0);
        clip.in_transition = Some(Transition::Fade { duration: 0.5 });
        clip.out_transition = Some(Transition::Fade { duration: 0.4 });
        let project = make_project_with_clip(clip);
        let edl = make_edl("raw.mp4", &[(1.0, 5.0), (10.0, 20.0), (30.0, 35.0)], 50.0);
        let outcome = apply_edl(&project, &edl, &ApplyOptions::default()).unwrap();
        let clips: Vec<&ClipLayer> = outcome.project.tracks[0]
            .layers
            .iter()
            .map(|l| match l {
                Layer::Clip(c) => c,
                _ => unreachable!(),
            })
            .collect();
        assert!(
            clips[0].in_transition.is_some(),
            "first clip keeps in_transition"
        );
        assert!(clips[0].out_transition.is_none());
        assert!(clips[1].in_transition.is_none());
        assert!(clips[1].out_transition.is_none());
        assert!(clips[2].in_transition.is_none());
        assert!(
            clips[2].out_transition.is_some(),
            "last clip keeps out_transition"
        );
    }

    #[test]
    fn transform_mask_motion_copied_verbatim() {
        let mut clip = make_clip("intro", "raw.mp4", 0.0, 50.0);
        clip.transform = Transform {
            x: 100.0,
            y: 200.0,
            scale: 1.5,
            opacity: 0.8,
            rotation: 0.0,
        };
        clip.mask = Some(Mask::Oval {
            width: 800,
            height: 1000,
            feather: 4.0,
        });
        clip.motion = Some(Motion::KenBurns {
            zoom_from: 1.0,
            zoom_to: 1.2,
            pan: [0.0, 0.0, 10.0, 10.0],
        });
        let project = make_project_with_clip(clip.clone());
        let edl = make_edl("raw.mp4", &[(1.0, 5.0), (10.0, 20.0)], 50.0);
        let outcome = apply_edl(&project, &edl, &ApplyOptions::default()).unwrap();
        for layer in &outcome.project.tracks[0].layers {
            let c = match layer {
                Layer::Clip(c) => c,
                _ => unreachable!(),
            };
            assert_eq!(c.transform, clip.transform);
            assert_eq!(c.mask, clip.mask);
            assert_eq!(c.motion, clip.motion);
        }
    }

    #[test]
    fn canvas_duration_bumped_when_trimmed_extends_past() {
        let mut project = make_project_with_clip(make_clip("intro", "raw.mp4", 0.0, 5.0));
        project.canvas.duration = 5.0;
        let edl = make_edl("raw.mp4", &[(1.0, 5.0), (10.0, 25.0)], 50.0);
        let outcome = apply_edl(&project, &edl, &ApplyOptions::default()).unwrap();
        // First range duration 4.0, second 15.0 → cumulative end = 19.0.
        assert_eq!(outcome.project.canvas.duration, 19.0);
    }

    #[test]
    fn canvas_duration_preserved_when_already_larger() {
        let mut project = make_project_with_clip(make_clip("intro", "raw.mp4", 0.0, 5.0));
        project.canvas.duration = 100.0;
        let edl = make_edl("raw.mp4", &[(1.0, 5.0)], 50.0);
        let outcome = apply_edl(&project, &edl, &ApplyOptions::default()).unwrap();
        assert_eq!(outcome.project.canvas.duration, 100.0);
    }

    #[test]
    fn ambiguous_clip_without_id_errors() {
        let mut project = make_project_with_clip(make_clip("a", "raw.mp4", 0.0, 5.0));
        project.tracks[0]
            .layers
            .push(Layer::Clip(make_clip("b", "raw.mp4", 5.0, 10.0)));
        let edl = make_edl("raw.mp4", &[(1.0, 4.0)], 50.0);
        let err = apply_edl(&project, &edl, &ApplyOptions::default()).unwrap_err();
        assert!(matches!(err, ApplyError::AmbiguousClip));
    }

    #[test]
    fn clip_not_found_errors() {
        let project = make_project_with_clip(make_clip("a", "raw.mp4", 0.0, 5.0));
        let edl = make_edl("raw.mp4", &[(1.0, 4.0)], 50.0);
        let err = apply_edl(
            &project,
            &edl,
            &ApplyOptions {
                clip_id: Some("nonexistent".into()),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(matches!(err, ApplyError::ClipNotFound(_)));
    }

    #[test]
    fn already_trimmed_clip_errors() {
        let mut clip = make_clip("a", "raw.mp4", 0.0, 5.0);
        clip.src_in = Some(1.0);
        let project = make_project_with_clip(clip);
        let edl = make_edl("raw.mp4", &[(1.0, 4.0)], 50.0);
        let err = apply_edl(&project, &edl, &ApplyOptions::default()).unwrap_err();
        assert!(matches!(err, ApplyError::AlreadyTrimmed(_)));
    }

    #[test]
    fn empty_edl_errors() {
        let project = make_project_with_clip(make_clip("a", "raw.mp4", 0.0, 5.0));
        let edl = make_edl("raw.mp4", &[], 50.0);
        let err = apply_edl(&project, &edl, &ApplyOptions::default()).unwrap_err();
        assert!(matches!(err, ApplyError::EmptyEdl));
    }

    #[test]
    fn source_mismatch_warns_by_default() {
        let project = make_project_with_clip(make_clip("a", "clips/raw.mp4", 0.0, 5.0));
        let edl = make_edl("raw.mp4", &[(1.0, 4.0)], 50.0);
        let outcome = apply_edl(&project, &edl, &ApplyOptions::default()).unwrap();
        assert!(!outcome.warnings.is_empty());
        assert!(outcome.warnings[0].contains("source_path"));
    }

    #[test]
    fn source_mismatch_strict_errors() {
        let project = make_project_with_clip(make_clip("a", "clips/raw.mp4", 0.0, 5.0));
        let edl = make_edl("raw.mp4", &[(1.0, 4.0)], 50.0);
        let err = apply_edl(
            &project,
            &edl,
            &ApplyOptions {
                strict_source: true,
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(matches!(err, ApplyError::SourceMismatch { .. }));
    }

    #[test]
    fn track_filter_narrows_search() {
        let mut project = make_project_with_clip(make_clip("a", "raw.mp4", 0.0, 5.0));
        project.tracks.push(Track {
            id: "overlay".into(),
            kind: TrackKind::Video,
            layers: vec![Layer::Clip(make_clip("b", "raw.mp4", 0.0, 5.0))],
        });
        let edl = make_edl("raw.mp4", &[(1.0, 4.0)], 50.0);
        // Without filter: ambiguous.
        assert!(matches!(
            apply_edl(&project, &edl, &ApplyOptions::default()).unwrap_err(),
            ApplyError::AmbiguousClip
        ));
        // With track filter: resolves to overlay.
        let outcome = apply_edl(
            &project,
            &edl,
            &ApplyOptions {
                track: Some("overlay".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(outcome.track_id, "overlay");
        // overlay track now has 1 clip (replaced); main untouched.
        assert_eq!(project.tracks[0].layers.len(), 1);
    }
}
