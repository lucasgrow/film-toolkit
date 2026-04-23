//! Video-track compilation.

use filmkit_core::ir::{FlatLayer, FlatTrack};
use filmkit_core::schema::{
    ClipLayer, ColorLayer, Layer, Motion, SubtitlesLayer, TextLayer, TextPosition, TextStyle,
};

use super::GraphBuilder;
use super::mask::apply_mask;
use crate::graph::{Op, StreamLabel};

impl GraphBuilder<'_> {
    /// Composes every layer of a video track onto a running base stream and
    /// returns the updated base label.
    pub(crate) fn emit_video_track(
        &mut self,
        track: &FlatTrack,
        mut base: StreamLabel,
    ) -> StreamLabel {
        for layer in &track.layers {
            base = self.emit_video_layer(layer, base);
        }
        base
    }

    fn emit_video_layer(&mut self, layer: &FlatLayer, base: StreamLabel) -> StreamLabel {
        match &layer.layer {
            Layer::Clip(clip) => self.emit_clip_layer(&layer.id, clip, base),
            Layer::Text(text) => self.emit_text_layer(&layer.id, text, base),
            Layer::Subtitles(subs) => self.emit_subtitles_layer(&layer.id, subs, base),
            Layer::Color(color) => self.emit_color_layer(&layer.id, color, base),
            Layer::Audio(_) => base, // audio layers are handled by emit_audio_tracks
        }
    }

    fn emit_clip_layer(&mut self, id: &str, clip: &ClipLayer, base: StreamLabel) -> StreamLabel {
        let input_idx = self.add_input(clip.src.clone(), clip.src_in, clip.src_out);
        let raw = format!("{}:v", input_idx);
        let canvas_w = self.ir.canvas.width;
        let canvas_h = self.ir.canvas.height;

        // 1. Fit-contain scale: preserve source aspect, pad to canvas size.
        let scaled = self.next_label(&format!("{id}_scaled"));
        self.push_node(
            format!("{id}_scale_fit"),
            Op::ScaleFit {
                width: canvas_w,
                height: canvas_h,
                pad_color: self.ir.canvas.background.clone(),
            },
            vec![raw],
            vec![scaled.clone()],
        );

        // 2. Optional mask application.
        let masked = if let Some(mask) = &clip.mask {
            apply_mask(self, scaled, mask, id)
        } else {
            scaled
        };

        // 3. Optional Ken Burns motion.
        let with_motion = if let Some(motion) = &clip.motion {
            self.emit_motion(id, motion, masked, clip)
        } else {
            masked
        };

        // 4. Shift the clip to its `in_time` on the canvas timeline. `tpad`
        //    prepends `in_time` seconds of padding frames so downstream
        //    overlay sees the clip at the right moment; without this every
        //    clip would begin at t=0 and last clip in the chain would
        //    permanently cover earlier clips.
        let shifted = if clip.in_time > 0.0 {
            let next = self.next_label(&format!("{id}_tpad"));
            self.push_node(
                format!("{id}_tpad"),
                Op::Tpad {
                    start_duration: clip.in_time,
                    color: "black@0".to_string(),
                },
                vec![with_motion],
                vec![next.clone()],
            );
            next
        } else {
            with_motion
        };

        // 5. Overlay onto the running base, gated by the layer's [in, out)
        //    window so clips replace each other in sequence.
        let overlaid = self.next_label(&format!("{id}_out"));
        let x = clip.transform.x as i32;
        let y = clip.transform.y as i32;
        let enable = format!("between(t,{},{})", clip.in_time, clip.out);
        self.push_node(
            format!("{id}_overlay"),
            Op::Overlay {
                x,
                y,
                enable: Some(enable),
            },
            vec![base, shifted],
            vec![overlaid.clone()],
        );
        overlaid
    }

    fn emit_motion(
        &mut self,
        id: &str,
        motion: &Motion,
        input: StreamLabel,
        clip: &ClipLayer,
    ) -> StreamLabel {
        match motion {
            Motion::KenBurns {
                zoom_from,
                zoom_to,
                pan,
            } => {
                let duration_frames = ((clip.out - clip.in_time) * self.ir.canvas.fps as f64)
                    .round()
                    .max(1.0) as u32;
                let z_expr = format!("'{zoom_from}+({zoom_to}-{zoom_from})*on/{duration_frames}'");
                let x_expr = format!("'{}+({}-{})*on/{duration_frames}'", pan[0], pan[2], pan[0]);
                let y_expr = format!("'{}+({}-{})*on/{duration_frames}'", pan[1], pan[3], pan[1]);
                let out = self.next_label(&format!("{id}_zp"));
                let canvas = &self.ir.canvas;
                self.push_node(
                    format!("{id}_zoompan"),
                    Op::ZoomPan {
                        z_expr,
                        x_expr,
                        y_expr,
                        d: duration_frames,
                        fps: canvas.fps,
                        w: canvas.width,
                        h: canvas.height,
                    },
                    vec![input],
                    vec![out.clone()],
                );
                out
            }
        }
    }

    fn emit_text_layer(&mut self, id: &str, text: &TextLayer, base: StreamLabel) -> StreamLabel {
        // FFmpeg 8.x renders a glyph for embedded LF characters, so we emit one
        // `drawtext` per line with an incrementing y offset. The alternative
        // (`textfile=`) requires filesystem I/O the compiler tries to avoid.
        let enable = format!("between(t,{},{})", text.in_time, text.out);
        let (stroke_w, stroke_color) = text
            .style
            .stroke
            .as_ref()
            .map(|s| (s.width, s.color.clone()))
            .unwrap_or((0, "#00000000".to_string()));
        let line_height = text.style.line_height.unwrap_or(1.2);
        let line_step = (f64::from(text.style.size) * line_height).round() as i32;

        let lines: Vec<&str> = text.value.split('\n').collect();
        let mut current = base;
        for (line_idx, line) in lines.iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            let (x_expr, y_base) = text_xy(&text.style);
            let y_expr = match text.style.position {
                TextPosition::Top => {
                    format!("{}+{}", y_base, (line_idx as i32) * line_step)
                }
                TextPosition::Center => format!(
                    "({y_base})+{}",
                    (line_idx as i32 - (lines.len() as i32 - 1) / 2) * line_step
                ),
                TextPosition::Bottom => format!(
                    "{y_base}-{}",
                    ((lines.len() - 1) as i32 - line_idx as i32) * line_step
                ),
            };
            let next = self.next_label(&format!("{id}_text_{line_idx}"));
            self.push_node(
                format!("{id}_drawtext_{line_idx}"),
                Op::DrawText {
                    text: (*line).to_string(),
                    fontfile: resolve_font(&text.style.font),
                    fontsize: text.style.size,
                    fontcolor: text.style.color.clone(),
                    x: x_expr,
                    y: y_expr,
                    enable: enable.clone(),
                    stroke_w,
                    stroke_color: stroke_color.clone(),
                },
                vec![current.clone()],
                vec![next.clone()],
            );
            current = next;
        }
        current
    }

    fn emit_subtitles_layer(
        &mut self,
        id: &str,
        subs: &SubtitlesLayer,
        base: StreamLabel,
    ) -> StreamLabel {
        let out = self.next_label(&format!("{id}_subs"));
        let resolved = if subs.src.is_absolute() {
            subs.src.clone()
        } else {
            self.ir.project_root.join(&subs.src)
        };
        self.push_node(
            format!("{id}_subtitles"),
            Op::Subtitles {
                path: resolved,
                fontsdir: None,
                force_style: String::new(),
            },
            vec![base],
            vec![out.clone()],
        );
        out
    }

    fn emit_color_layer(&mut self, id: &str, color: &ColorLayer, base: StreamLabel) -> StreamLabel {
        let canvas = &self.ir.canvas;
        let duration = color.out - color.in_time;
        let src = self.next_label(&format!("{id}_fill"));
        self.push_node(
            format!("{id}_colorsrc"),
            Op::ColorSrc {
                color: color.value.clone(),
                width: canvas.width,
                height: canvas.height,
                fps: canvas.fps,
                duration,
            },
            vec![],
            vec![src.clone()],
        );
        let out = self.next_label(&format!("{id}_out"));
        let enable = format!("between(t,{},{})", color.in_time, color.out);
        self.push_node(
            format!("{id}_overlay"),
            Op::Overlay {
                x: 0,
                y: 0,
                enable: Some(enable),
            },
            vec![base, src],
            vec![out.clone()],
        );
        out
    }
}

fn text_xy(style: &TextStyle) -> (String, String) {
    let x = "(w-text_w)/2".to_string();
    let margin_y = style.margin_y;
    let y = match style.position {
        TextPosition::Top => format!("{margin_y}"),
        TextPosition::Center => "(h-text_h)/2".to_string(),
        TextPosition::Bottom => format!("h-text_h-{}", margin_y.abs()),
    };
    (x, y)
}

/// Placeholder: resolve a font family name or file path. Real implementation
/// lives in task-16 once the CLI can talk to fontconfig.
fn resolve_font(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(name)
}
