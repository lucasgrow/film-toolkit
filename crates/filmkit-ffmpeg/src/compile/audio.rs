//! Audio-track compilation.
//!
//! Every audio layer becomes one processed stream; all streams are mixed
//! together at the end with `amix`. Sidechain ducking will be wired when
//! the ffmpeg executor lands (task-13).

use filmkit_core::ir::FlatTrack;
use filmkit_core::schema::{AudioLayer, Layer, TrackKind};

use super::GraphBuilder;
use crate::graph::{FadeType, Op, StreamLabel};

impl GraphBuilder<'_> {
    /// Emits every audio layer in every audio track, returning the list of
    /// resulting stream labels ready for mixing.
    pub(crate) fn emit_audio_tracks(&mut self, tracks: &[FlatTrack]) -> Vec<StreamLabel> {
        let mut streams = Vec::new();
        for track in tracks {
            if !matches!(track.kind, TrackKind::Audio) {
                continue;
            }
            for layer in &track.layers {
                if let Layer::Audio(audio) = &layer.layer {
                    streams.push(self.emit_audio_layer(&layer.id, audio));
                }
            }
        }
        streams
    }

    fn emit_audio_layer(&mut self, id: &str, audio: &AudioLayer) -> StreamLabel {
        let input_idx = self.add_input(audio.src.clone(), audio.src_in, audio.src_out);
        let raw = format!("{}:a", input_idx);

        let mut current = raw;

        if audio.volume_db != 0.0 {
            let next = self.next_label(&format!("{id}_vol"));
            self.push_node(
                format!("{id}_volume"),
                Op::Volume {
                    db: audio.volume_db,
                },
                vec![current],
                vec![next.clone()],
            );
            current = next;
        }

        if audio.fade_in > 0.0 {
            let next = self.next_label(&format!("{id}_fi"));
            self.push_node(
                format!("{id}_afade_in"),
                Op::AFade {
                    fade_type: FadeType::In,
                    start: audio.in_time,
                    duration: audio.fade_in,
                },
                vec![current],
                vec![next.clone()],
            );
            current = next;
        }

        if audio.fade_out > 0.0 {
            let next = self.next_label(&format!("{id}_fo"));
            self.push_node(
                format!("{id}_afade_out"),
                Op::AFade {
                    fade_type: FadeType::Out,
                    start: audio.out - audio.fade_out,
                    duration: audio.fade_out,
                },
                vec![current],
                vec![next.clone()],
            );
            current = next;
        }

        current
    }

    /// Combines all processed audio streams into the final output stream.
    pub(crate) fn finalize_audio(&mut self, streams: Vec<StreamLabel>) -> StreamLabel {
        if streams.is_empty() {
            // No audio: emit a silent stream matching the canvas duration.
            let idx = self.add_input(
                std::path::PathBuf::from("anullsrc"),
                None,
                Some(self.ir.canvas.duration),
            );
            return format!("{idx}:a");
        }
        if streams.len() == 1 {
            return streams.into_iter().next().unwrap();
        }
        let count = streams.len() as u32;
        let out = self.next_label("amix");
        let weights = vec![1.0; streams.len()];
        self.push_node(
            "audio_mix",
            Op::AMix {
                inputs: count,
                duration: "longest".to_string(),
                weights,
            },
            streams,
            vec![out.clone()],
        );
        out
    }
}
