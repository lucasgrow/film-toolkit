//! `filmkit add-subtitles` — append a burned-in subtitles layer.

use filmkit_core::schema::{Layer, SubtitlesLayer, TrackKind};

use crate::cli::AddSubtitlesArgs;

use super::project_io;

/// Execute `filmkit add-subtitles`.
pub fn run(args: AddSubtitlesArgs) -> anyhow::Result<()> {
    let mut project = project_io::load(&args.project)?;
    let layer = Layer::Subtitles(SubtitlesLayer {
        id: args.id,
        src: args.src,
        in_time: 0.0,
        out: project.canvas.duration,
    });
    project_io::get_or_create_track(&mut project, &args.track, TrackKind::Video)
        .layers
        .push(layer);
    project_io::save(&args.project, &project)?;
    Ok(())
}
