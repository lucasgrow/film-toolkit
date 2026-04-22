//! `filmkit add-clip` — append a clip layer.

use anyhow::Context;
use filmkit_core::schema::{ClipLayer, Layer, Mask, Motion, TrackKind, Transform};

use crate::cli::AddClipArgs;

use super::project_io;

/// Execute `filmkit add-clip`.
pub fn run(args: AddClipArgs) -> anyhow::Result<()> {
    let mut project = project_io::load(&args.project)?;
    let in_time = args
        .in_time
        .unwrap_or_else(|| next_in_time(&project, &args.track));
    if args.out <= in_time {
        anyhow::bail!(
            "--out ({}) must be greater than --in ({})",
            args.out,
            in_time
        );
    }

    let layer = Layer::Clip(ClipLayer {
        id: args.id,
        src: args.src,
        in_time,
        out: args.out,
        src_in: args.src_in,
        src_out: args.src_out,
        transform: Transform {
            x: args.x.unwrap_or(0.0),
            y: args.y.unwrap_or(0.0),
            scale: 1.0,
            opacity: 1.0,
            rotation: 0.0,
        },
        mask: args.mask.as_deref().map(parse_mask).transpose()?,
        motion: if args.ken_burns {
            Some(default_ken_burns())
        } else {
            None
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

fn next_in_time(project: &filmkit_core::schema::Project, track_id: &str) -> f64 {
    project
        .tracks
        .iter()
        .find(|t| t.id == track_id)
        .map(|t| t.layers.iter().map(layer_out).fold(0.0_f64, f64::max))
        .unwrap_or(0.0)
}

fn layer_out(layer: &Layer) -> f64 {
    match layer {
        Layer::Clip(l) => l.out,
        Layer::Text(l) => l.out,
        Layer::Subtitles(l) => l.out,
        Layer::Audio(l) => l.out,
        Layer::Color(l) => l.out,
    }
}

fn parse_mask(spec: &str) -> anyhow::Result<Mask> {
    let (kind, params) = spec
        .split_once(':')
        .with_context(|| format!("invalid --mask '{spec}' (expected KIND:PARAMS)"))?;
    match kind {
        "oval" => {
            let (w, h) = parse_size(params)?;
            Ok(Mask::Oval {
                width: w,
                height: h,
                feather: 8.0,
            })
        }
        "rect" => {
            let (w, h) = parse_size(params)?;
            Ok(Mask::Rect {
                width: w,
                height: h,
                corner_radius: 0.0,
                feather: 0.0,
            })
        }
        "png" => Ok(Mask::Png { src: params.into() }),
        other => anyhow::bail!("unknown mask kind '{other}' (expected oval, rect, png)"),
    }
}

fn parse_size(s: &str) -> anyhow::Result<(u32, u32)> {
    let (w, h) = s
        .split_once('x')
        .with_context(|| format!("invalid mask size '{s}' (expected WxH)"))?;
    Ok((w.parse()?, h.parse()?))
}

fn default_ken_burns() -> Motion {
    Motion::KenBurns {
        zoom_from: 1.0,
        zoom_to: 1.12,
        pan: [0.0, 0.0, 0.0, -40.0],
    }
}
