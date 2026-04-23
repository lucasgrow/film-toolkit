//! Compiler snapshot tests.
//!
//! These lock the `filter_complex` string produced by `compile + emit` for a
//! small set of hand-crafted `FlatProject`s. Integration tests that actually
//! invoke ffmpeg live in `tests/` (task-14).

use std::path::PathBuf;

use filmkit_core::ir::{FlatLayer, FlatProject, FlatTrack};
use filmkit_core::schema::{
    AudioLayer, Canvas, ClipLayer, ColorLayer, Duck, Layer, Mask, Motion, Stroke, SubtitlesLayer,
    TextAlign, TextLayer, TextPosition, TextStyle, TrackKind, Transform,
};

use crate::compile::emit::escape_drawtext;
use crate::compile::{compile, emit_filter_complex};

fn canvas(duration: f64) -> Canvas {
    Canvas {
        width: 1080,
        height: 1920,
        fps: 30,
        duration,
        background: "#000000".to_string(),
    }
}

fn project_root() -> PathBuf {
    PathBuf::from("/tmp/fixture")
}

fn ir_color_only() -> FlatProject {
    FlatProject {
        canvas: canvas(5.0),
        project_root: project_root(),
        tracks: vec![FlatTrack {
            id: "main".to_string(),
            kind: TrackKind::Video,
            z_index: 0,
            layers: vec![FlatLayer {
                id: "fill".to_string(),
                layer: Layer::Color(ColorLayer {
                    id: Some("fill".into()),
                    value: "#FFFFFF".into(),
                    in_time: 0.0,
                    out: 5.0,
                }),
            }],
        }],
    }
}

fn ir_clip_oval_ken_burns() -> FlatProject {
    FlatProject {
        canvas: canvas(4.0),
        project_root: project_root(),
        tracks: vec![FlatTrack {
            id: "video".to_string(),
            kind: TrackKind::Video,
            z_index: 0,
            layers: vec![FlatLayer {
                id: "shot-01".to_string(),
                layer: Layer::Clip(ClipLayer {
                    id: Some("shot-01".into()),
                    src: PathBuf::from("clips/shot-01.mp4"),
                    in_time: 0.0,
                    out: 4.0,
                    src_in: None,
                    src_out: None,
                    transform: Transform {
                        x: 0.0,
                        y: 600.0,
                        scale: 1.0,
                        opacity: 1.0,
                        rotation: 0.0,
                    },
                    mask: Some(Mask::Oval {
                        width: 900,
                        height: 1100,
                        feather: 8.0,
                    }),
                    motion: Some(Motion::KenBurns {
                        zoom_from: 1.0,
                        zoom_to: 1.12,
                        pan: [0.0, 0.0, 0.0, -40.0],
                    }),
                    in_transition: None,
                    out_transition: None,
                }),
            }],
        }],
    }
}

fn ir_text_only() -> FlatProject {
    FlatProject {
        canvas: canvas(10.0),
        project_root: project_root(),
        tracks: vec![FlatTrack {
            id: "overlay".to_string(),
            kind: TrackKind::Video,
            z_index: 0,
            layers: vec![FlatLayer {
                id: "hook".to_string(),
                layer: Layer::Text(TextLayer {
                    id: Some("hook".into()),
                    value: "UM FRADE SOZINHO".into(),
                    in_time: 0.0,
                    out: 10.0,
                    style: TextStyle {
                        font: "Playfair Display Bold".into(),
                        size: 52,
                        color: "#FFFFFF".into(),
                        stroke: Some(Stroke {
                            width: 2,
                            color: "#000000".into(),
                        }),
                        align: TextAlign::Center,
                        position: TextPosition::Top,
                        margin_y: 120,
                        margin_x: 0,
                        line_height: None,
                    },
                    in_transition: None,
                    out_transition: None,
                }),
            }],
        }],
    }
}

fn ir_subtitles() -> FlatProject {
    FlatProject {
        canvas: canvas(10.0),
        project_root: project_root(),
        tracks: vec![FlatTrack {
            id: "captions".to_string(),
            kind: TrackKind::Video,
            z_index: 0,
            layers: vec![FlatLayer {
                id: "caps".into(),
                layer: Layer::Subtitles(SubtitlesLayer {
                    id: Some("caps".into()),
                    src: PathBuf::from("captions.ass"),
                    in_time: 0.0,
                    out: 10.0,
                }),
            }],
        }],
    }
}

fn ir_audio_with_duck() -> FlatProject {
    FlatProject {
        canvas: canvas(10.0),
        project_root: project_root(),
        tracks: vec![
            FlatTrack {
                id: "voice".to_string(),
                kind: TrackKind::Audio,
                z_index: 0,
                layers: vec![FlatLayer {
                    id: "narration".into(),
                    layer: Layer::Audio(AudioLayer {
                        id: Some("narration".into()),
                        src: PathBuf::from("audio/narr.mp3"),
                        in_time: 0.0,
                        out: 10.0,
                        src_in: None,
                        src_out: None,
                        volume_db: 0.0,
                        fade_in: 0.0,
                        fade_out: 0.0,
                        duck: None,
                    }),
                }],
            },
            FlatTrack {
                id: "music".to_string(),
                kind: TrackKind::Audio,
                z_index: 1,
                layers: vec![FlatLayer {
                    id: "trilha".into(),
                    layer: Layer::Audio(AudioLayer {
                        id: Some("trilha".into()),
                        src: PathBuf::from("audio/trilha.mp3"),
                        in_time: 0.0,
                        out: 10.0,
                        src_in: None,
                        src_out: None,
                        volume_db: -18.0,
                        fade_in: 1.0,
                        fade_out: 1.0,
                        duck: Some(Duck {
                            sidechain: "voice".into(),
                            threshold_db: -20.0,
                            ratio: 4.0,
                        }),
                    }),
                }],
            },
        ],
    }
}

#[test]
fn snapshot_color_only() {
    let graph = compile(&ir_color_only());
    insta::assert_snapshot!(emit_filter_complex(&graph));
}

#[test]
fn snapshot_clip_oval_ken_burns() {
    let graph = compile(&ir_clip_oval_ken_burns());
    insta::assert_snapshot!(emit_filter_complex(&graph));
}

#[test]
fn snapshot_text_only() {
    let graph = compile(&ir_text_only());
    insta::assert_snapshot!(emit_filter_complex(&graph));
}

#[test]
fn snapshot_subtitles() {
    let graph = compile(&ir_subtitles());
    insta::assert_snapshot!(emit_filter_complex(&graph));
}

#[test]
fn snapshot_audio_with_duck() {
    let graph = compile(&ir_audio_with_duck());
    insta::assert_snapshot!(emit_filter_complex(&graph));
}

#[test]
fn drawtext_escapes_colons_and_backslashes() {
    let escaped = escape_drawtext(r"Jesus said: \see here");
    // Raw colons and backslashes must be preceded by `\` in the output.
    assert!(!escaped.contains("d: "));
    assert!(escaped.contains("\\:"));
    assert!(escaped.contains("\\\\"));
}

#[test]
fn drawtext_escapes_quotes_percent_comma_brackets() {
    let escaped = escape_drawtext(r#"I'm 100%, [ready]"#);
    assert!(escaped.contains("\\'"));
    assert!(escaped.contains("\\%"));
    assert!(escaped.contains("\\,"));
    assert!(escaped.contains("\\["));
    assert!(escaped.contains("\\]"));
}

#[test]
fn drawtext_preserves_newlines() {
    let escaped = escape_drawtext("line1\nline2");
    assert_eq!(escaped, "line1\nline2");
}

#[test]
fn drawtext_collapses_escape_sequences_to_real_chars() {
    let escaped = escape_drawtext(r"line1\nline2\tend");
    assert_eq!(escaped, "line1\nline2\tend");
}
