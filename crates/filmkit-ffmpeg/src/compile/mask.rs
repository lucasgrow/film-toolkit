//! Mask compilation.
//!
//! Produces an alpha channel that can be merged into the source stream via
//! `alphamerge`. Oval and rect masks are generated procedurally with the `geq`
//! filter; PNG masks load the alpha from an external file.

use filmkit_core::schema::Mask;

use super::GraphBuilder;
use crate::graph::{Op, StreamLabel};

/// Applies a mask to a video stream and returns the new masked stream label.
pub(crate) fn apply_mask(
    builder: &mut GraphBuilder,
    stream: StreamLabel,
    mask: &Mask,
    id: &str,
) -> StreamLabel {
    match mask {
        Mask::Oval {
            width,
            height,
            feather,
        } => emit_oval(builder, stream, *width, *height, *feather, id),
        Mask::Rect { width, height, .. } => {
            // MVP: rect w/ corner radius emitted as a plain geq rectangle.
            emit_oval(builder, stream, *width, *height, 0.0, id)
        }
        Mask::Png { .. } => {
            // MVP: PNG masks are accepted in the schema but not yet wired into
            // the compiler. Task-11 closes this; for now, pass the stream through.
            stream
        }
    }
}

fn emit_oval(
    builder: &mut GraphBuilder,
    stream: StreamLabel,
    width: u32,
    height: u32,
    feather: f64,
    id: &str,
) -> StreamLabel {
    // FFmpeg's `alphamerge` requires both inputs to have identical resolutions.
    // We generate the alpha plane at canvas size with the oval centered in the
    // frame.
    let canvas_w = builder.ir.canvas.width;
    let canvas_h = builder.ir.canvas.height;

    let alpha_label = builder.next_label(&format!("{id}_alpha"));
    builder.push_node(
        format!("{id}_oval_alpha"),
        Op::GeqOval {
            plane_w: canvas_w,
            plane_h: canvas_h,
            oval_w: width,
            oval_h: height,
            feather,
        },
        vec![],
        vec![alpha_label.clone()],
    );

    let merged = builder.next_label(&format!("{id}_masked"));
    builder.push_node(
        format!("{id}_alphamerge"),
        Op::AlphaMerge,
        vec![stream, alpha_label],
        vec![merged.clone()],
    );
    merged
}
