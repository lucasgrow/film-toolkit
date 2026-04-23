//! Render-graph → `filter_complex` string emission.

use std::fmt::Write as _;

use crate::graph::{Node, Op, RenderGraph};

/// Emits an FFmpeg `filter_complex` string from a [`RenderGraph`].
///
/// The return value is one `filter;filter;...` chain suitable for passing
/// directly to the `-filter_complex` flag. Stream labels are wrapped in
/// brackets to match FFmpeg syntax.
#[must_use]
pub fn emit_filter_complex(graph: &RenderGraph) -> String {
    let mut out = String::new();
    for (i, node) in graph.nodes.iter().enumerate() {
        if i > 0 {
            out.push(';');
        }
        out.push_str(&emit_node(node));
    }
    out
}

fn emit_node(node: &Node) -> String {
    let mut out = String::new();
    for s in &node.inputs {
        let _ = write!(out, "[{s}]");
    }
    out.push_str(&emit_filter(&node.op));
    for s in &node.outputs {
        let _ = write!(out, "[{s}]");
    }
    out
}

fn emit_filter(op: &Op) -> String {
    match op {
        Op::Scale { width, height } => format!("scale={width}:{height}"),
        Op::ScaleFit {
            width,
            height,
            pad_color,
        } => format!(
            "scale={width}:{height}:force_original_aspect_ratio=decrease,\
             pad={width}:{height}:(ow-iw)/2:(oh-ih)/2:color={pad_color},\
             setsar=1"
        ),
        Op::Crop {
            x,
            y,
            width,
            height,
        } => format!("crop={width}:{height}:{x}:{y}"),
        Op::Pad {
            width,
            height,
            x,
            y,
            color,
        } => format!("pad={width}:{height}:{x}:{y}:{color}"),
        Op::Overlay { x, y, enable } => match enable {
            Some(e) => format!("overlay=x={x}:y={y}:enable='{e}'"),
            None => format!("overlay=x={x}:y={y}"),
        },
        Op::Tpad {
            start_duration,
            color,
        } => format!("tpad=start_duration={start_duration}:start_mode=add:color={color}"),
        Op::Format { pix_fmt } => format!("format=pix_fmt={pix_fmt}"),
        Op::Setsar { ratio } => format!("setsar={ratio}"),
        Op::Trim { start, end } => format!("trim=start={start}:end={end}"),
        Op::Setpts { expr } => format!("setpts={expr}"),
        Op::ZoomPan {
            z_expr,
            x_expr,
            y_expr,
            d,
            fps,
            w,
            h,
        } => format!("zoompan=z={z_expr}:x={x_expr}:y={y_expr}:d={d}:fps={fps}:s={w}x{h}"),
        Op::AlphaMerge => "alphamerge".to_string(),
        Op::GeqOval {
            plane_w,
            plane_h,
            oval_w,
            oval_h,
            feather: _,
        } => {
            // Centre of the plane; oval half-extents come from the mask dims.
            let cx = plane_w / 2;
            let cy = plane_h / 2;
            let hw = oval_w / 2;
            let hh = oval_h / 2;
            format!(
                "color=black:s={plane_w}x{plane_h},\
                 geq=lum='if(lte(pow((X-{cx})/{hw}\\,2)+pow((Y-{cy})/{hh}\\,2)\\,1)\\,255\\,0)'"
            )
        }
        Op::DrawText {
            text,
            fontfile,
            fontsize,
            fontcolor,
            x,
            y,
            enable,
            stroke_w,
            stroke_color,
        } => {
            let text = escape_drawtext(text);
            let font = fontfile.display();
            let mut s = format!(
                "drawtext=text='{text}':fontfile='{font}':fontsize={fontsize}:fontcolor={fontcolor}:x={x}:y={y}:enable='{enable}'"
            );
            if *stroke_w > 0 {
                let _ = write!(s, ":bordercolor={stroke_color}:borderw={stroke_w}");
            }
            s
        }
        Op::Subtitles {
            path,
            fontsdir,
            force_style,
        } => {
            // FFmpeg's filter_complex does not honour shell-style single quotes;
            // we escape special characters in-place instead.
            let path = escape_subtitles_path(&path.display().to_string());
            let mut s = format!("subtitles={path}");
            if let Some(dir) = fontsdir {
                let d = escape_subtitles_path(&dir.display().to_string());
                let _ = write!(s, ":fontsdir={d}");
            }
            if !force_style.is_empty() {
                let _ = write!(s, ":force_style={force_style}");
            }
            s
        }
        Op::ColorSrc {
            color,
            width,
            height,
            fps,
            duration,
        } => format!("color=c={color}:s={width}x{height}:r={fps}:d={duration}"),
        Op::Fade {
            fade_type,
            start,
            duration,
        } => format!(
            "fade=t={}:st={start}:d={duration}",
            fade_type_str(fade_type)
        ),
        Op::Xfade {
            transition,
            duration,
            offset,
        } => format!("xfade=transition={transition}:duration={duration}:offset={offset}"),
        Op::ATrim { start, end } => format!("atrim=start={start}:end={end}"),
        Op::ASetpts { expr } => format!("asetpts={expr}"),
        Op::Volume { db } => format!("volume={db}dB"),
        Op::AFade {
            fade_type,
            start,
            duration,
        } => format!(
            "afade=t={}:st={start}:d={duration}",
            fade_type_str(fade_type)
        ),
        Op::SidechainCompress {
            threshold_db,
            ratio,
        } => format!("sidechaincompress=threshold={threshold_db}dB:ratio={ratio}"),
        Op::AMix {
            inputs,
            duration,
            weights,
        } => {
            let w = weights
                .iter()
                .map(std::string::ToString::to_string)
                .collect::<Vec<_>>()
                .join(" ");
            format!("amix=inputs={inputs}:duration={duration}:weights='{w}'")
        }
    }
}

fn fade_type_str(ft: &crate::graph::FadeType) -> &'static str {
    match ft {
        crate::graph::FadeType::In => "in",
        crate::graph::FadeType::Out => "out",
    }
}

/// Escape a string for FFmpeg `drawtext` text= parameter.
///
/// Escapes `\`, `'`, `:`, `%`, `,`, `[`, `]` per FFmpeg filter quoting rules.
/// JSON-level `\n` escape sequences and real newlines both become real
/// newlines in the output — that's how drawtext renders multi-line text
/// correctly.
#[must_use]
pub fn escape_drawtext(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                // Collapse `\n` / `\r` / `\t` / `\\` into their real characters
                // so drawtext renders multi-line overlays correctly.
                match chars.peek() {
                    Some('n') => {
                        chars.next();
                        out.push('\n');
                    }
                    Some('r') => {
                        chars.next();
                        out.push('\r');
                    }
                    Some('t') => {
                        chars.next();
                        out.push('\t');
                    }
                    Some('\\') => {
                        chars.next();
                        out.push_str("\\\\");
                    }
                    _ => out.push_str("\\\\"),
                }
            }
            '\'' => out.push_str("\\'"),
            ':' => out.push_str("\\:"),
            '%' => out.push_str("\\%"),
            ',' => out.push_str("\\,"),
            '[' => out.push_str("\\["),
            ']' => out.push_str("\\]"),
            c => out.push(c),
        }
    }
    out
}

fn escape_subtitles_path(path: &str) -> String {
    path.replace('\\', "/").replace(':', "\\:")
}
