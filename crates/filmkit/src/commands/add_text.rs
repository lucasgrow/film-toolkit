//! `filmkit add-text` — append a text overlay layer.

use filmkit_core::schema::{Layer, TextAlign, TextLayer, TextPosition, TextStyle, TrackKind};

use crate::cli::AddTextArgs;

use super::project_io;

/// Execute `filmkit add-text`.
pub fn run(args: AddTextArgs) -> anyhow::Result<()> {
    let mut project = project_io::load(&args.project)?;
    let (in_time, out) = if args.persistent {
        (0.0, project.canvas.duration)
    } else {
        let in_time = args.in_time.unwrap_or(0.0);
        let out = args.out.unwrap_or(project.canvas.duration);
        (in_time, out)
    };
    if out <= in_time {
        anyhow::bail!("out ({out}) must be greater than in ({in_time})");
    }

    let position = match args.position.as_str() {
        "top" => TextPosition::Top,
        "center" => TextPosition::Center,
        "bottom" => TextPosition::Bottom,
        other => anyhow::bail!("unknown --position '{other}' (expected top, center, bottom)"),
    };

    let layer = Layer::Text(TextLayer {
        id: args.id,
        value: args.value,
        in_time,
        out,
        style: TextStyle {
            font: args.font,
            size: args.size,
            color: args.color,
            stroke: None,
            align: TextAlign::Center,
            position,
            margin_y: 120,
            margin_x: 0,
            line_height: None,
        },
        in_transition: None,
        out_transition: None,
    });

    project_io::get_or_create_track(&mut project, &args.track, TrackKind::Video)
        .layers
        .push(layer);
    project_io::save(&args.project, &project)?;
    Ok(())
}
