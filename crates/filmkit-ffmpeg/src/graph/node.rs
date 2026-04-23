use std::path::PathBuf;

use super::stream::StreamLabel;

/// A single effect operation in the render graph.
///
/// One [`Node`] maps to one `filter_complex` filter invocation. `inputs` and
/// `outputs` carry the stream labels produced and consumed by the op.
#[derive(Debug, Clone)]
pub struct Node {
    /// Stable identifier used for debug output and error messages.
    pub id: String,
    /// The op this node performs.
    pub op: Op,
    /// Stream labels consumed by this op (in order).
    pub inputs: Vec<StreamLabel>,
    /// Stream labels produced by this op (in order).
    pub outputs: Vec<StreamLabel>,
}

/// The set of FFmpeg filter operations the compiler can emit.
#[derive(Debug, Clone)]
pub enum Op {
    // ===== Video =====
    /// `scale=w:h`.
    Scale {
        /// Target width in pixels.
        width: u32,
        /// Target height in pixels.
        height: u32,
    },
    /// `scale=w:h:force_original_aspect_ratio=decrease,pad=...` (fit-contain).
    ScaleFit {
        /// Target canvas width.
        width: u32,
        /// Target canvas height.
        height: u32,
        /// Pad colour (FFmpeg syntax, e.g. `black` or `#RRGGBB`).
        pad_color: String,
    },
    /// `crop=w:h:x:y`.
    Crop {
        /// Crop x-offset in pixels.
        x: i32,
        /// Crop y-offset in pixels.
        y: i32,
        /// Crop width.
        width: u32,
        /// Crop height.
        height: u32,
    },
    /// `pad=w:h:x:y:color`.
    Pad {
        /// Target width.
        width: u32,
        /// Target height.
        height: u32,
        /// Horizontal offset of the input within the padded canvas.
        x: i32,
        /// Vertical offset of the input within the padded canvas.
        y: i32,
        /// Pad fill color in FFmpeg syntax (`black`, `0x000000`, etc.).
        color: String,
    },
    /// `overlay=x:y[:enable=...]`.
    Overlay {
        /// Horizontal placement of the overlay.
        x: i32,
        /// Vertical placement of the overlay.
        y: i32,
        /// Optional enable expression (e.g. `between(t,0,4)`). When set, the
        /// overlay is only drawn when the expression evaluates to true.
        enable: Option<String>,
    },
    /// `tpad=start_duration=...:start_mode=add:color=...` — prepends blank
    /// frames so the source starts at a later timeline position.
    Tpad {
        /// How long to pad at the beginning (seconds).
        start_duration: f64,
        /// Pad fill colour.
        color: String,
    },
    /// `format=pix_fmt=...`.
    Format {
        /// Target pixel format (`yuv420p`, `rgba`, …).
        pix_fmt: String,
    },
    /// `setsar=ratio`.
    Setsar {
        /// Sample aspect ratio expression (e.g. `1/1`).
        ratio: String,
    },
    /// `trim=start:end`.
    Trim {
        /// Start time in seconds.
        start: f64,
        /// End time in seconds.
        end: f64,
    },
    /// `setpts=expr`.
    Setpts {
        /// Expression applied to PTS.
        expr: String,
    },
    /// `zoompan=z=...:x=...:y=...:d=...:fps=...:s=WxH`.
    ZoomPan {
        /// Zoom expression.
        z_expr: String,
        /// X-pan expression.
        x_expr: String,
        /// Y-pan expression.
        y_expr: String,
        /// Duration in frames.
        d: u32,
        /// Output fps.
        fps: u32,
        /// Output width.
        w: u32,
        /// Output height.
        h: u32,
    },
    /// `alphamerge` — merge an RGB stream with an alpha mask.
    AlphaMerge,
    /// `geq` expression that paints an oval alpha mask at canvas size.
    GeqOval {
        /// Alpha plane width (usually the canvas width).
        plane_w: u32,
        /// Alpha plane height (usually the canvas height).
        plane_h: u32,
        /// Oval width in pixels.
        oval_w: u32,
        /// Oval height in pixels.
        oval_h: u32,
        /// Edge feather radius (pixels).
        feather: f64,
    },
    /// `drawtext` overlay.
    DrawText {
        /// Text value (already escape-sanitized).
        text: String,
        /// Font file path (fontfile=...).
        fontfile: PathBuf,
        /// Font size in pixels.
        fontsize: u32,
        /// Font color in `0xRRGGBB[AA]` form.
        fontcolor: String,
        /// X expression.
        x: String,
        /// Y expression.
        y: String,
        /// `enable` expression (e.g. `between(t,0,10)`).
        enable: String,
        /// Stroke width (0 = no stroke).
        stroke_w: u32,
        /// Stroke color.
        stroke_color: String,
    },
    /// `subtitles=...:force_style=...`.
    Subtitles {
        /// Path to the `.ass` or `.srt` file.
        path: PathBuf,
        /// Optional `fontsdir` for font resolution.
        fontsdir: Option<PathBuf>,
        /// `force_style` string (ASS-style inline override).
        force_style: String,
    },
    /// `color=c=...:s=WxH:r=FPS:d=DURATION`.
    ColorSrc {
        /// Color in FFmpeg syntax.
        color: String,
        /// Output width.
        width: u32,
        /// Output height.
        height: u32,
        /// Output fps.
        fps: u32,
        /// Duration in seconds.
        duration: f64,
    },
    /// `fade=t=in|out:st=...:d=...`.
    Fade {
        /// Fade direction.
        fade_type: FadeType,
        /// Fade start time (seconds).
        start: f64,
        /// Fade duration (seconds).
        duration: f64,
    },
    /// `xfade=transition=...:duration=...:offset=...`.
    Xfade {
        /// Transition name (`fade`, `slideleft`, `wipeleft`, …).
        transition: String,
        /// Transition duration.
        duration: f64,
        /// Offset from the first input at which the transition starts.
        offset: f64,
    },

    // ===== Audio =====
    /// `atrim=start:end`.
    ATrim {
        /// Start time.
        start: f64,
        /// End time.
        end: f64,
    },
    /// `asetpts=expr`.
    ASetpts {
        /// PTS expression.
        expr: String,
    },
    /// `volume=<db>dB`.
    Volume {
        /// Gain in dB.
        db: f64,
    },
    /// `afade=t=in|out:st=...:d=...`.
    AFade {
        /// Fade direction.
        fade_type: FadeType,
        /// Fade start.
        start: f64,
        /// Fade duration.
        duration: f64,
    },
    /// `sidechaincompress=threshold=...:ratio=...`.
    SidechainCompress {
        /// Threshold in dB.
        threshold_db: f64,
        /// Compression ratio.
        ratio: f64,
    },
    /// `amix=inputs=N:duration=...:weights=...`.
    AMix {
        /// Number of inputs.
        inputs: u32,
        /// Duration mode (`longest`, `shortest`, `first`).
        duration: String,
        /// Per-input mix weights.
        weights: Vec<f64>,
    },
}

/// Fade direction for [`Op::Fade`] and [`Op::AFade`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FadeType {
    /// Fade from silence/black to the source.
    In,
    /// Fade from the source to silence/black.
    Out,
}
