//! `filmkit add-audio` — append an audio layer.

use filmkit_core::schema::{AudioLayer, Duck, Layer, TrackKind};

use crate::cli::AddAudioArgs;

use super::project_io;

/// Execute `filmkit add-audio`.
pub fn run(args: AddAudioArgs) -> anyhow::Result<()> {
    let mut project = project_io::load(&args.project)?;
    if args.out <= args.in_time {
        anyhow::bail!(
            "--out ({}) must be greater than --in ({})",
            args.out,
            args.in_time
        );
    }

    let duck = if args.duck {
        Some(Duck {
            sidechain: args.duck_sidechain.unwrap_or_else(|| "voice".to_string()),
            threshold_db: -20.0,
            ratio: 4.0,
        })
    } else {
        None
    };

    let layer = Layer::Audio(AudioLayer {
        id: args.id,
        src: args.src,
        in_time: args.in_time,
        out: args.out,
        src_in: None,
        src_out: None,
        volume_db: args.volume_db,
        fade_in: 0.0,
        fade_out: 0.0,
        duck,
    });

    project_io::get_or_create_track(&mut project, &args.track, TrackKind::Audio)
        .layers
        .push(layer);
    project_io::save(&args.project, &project)?;
    Ok(())
}
