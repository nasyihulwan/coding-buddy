//! Data shapes Claude sends to the board. The JSON schema of these types is
//! what Claude sees in the tool definitions, so doc comments matter.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ShowLessonRequest {
    /// Short title of this lesson step, e.g. "Ownership: move vs copy".
    pub title: String,
    /// The explanation shown on the board, in Markdown (headings, lists,
    /// **bold**, `inline code`, ```rust fenced code```). Write it in the
    /// learner's language.
    pub transcript: String,
    /// Optional plain-text narration read aloud by browser text-to-speech.
    /// Omit to read the transcript itself (code blocks are skipped). Keep it
    /// conversational, no Markdown.
    #[serde(default)]
    pub speech: Option<String>,
    /// Read aloud automatically if the learner enabled auto-read. Default true.
    #[serde(default)]
    pub speak: Option<bool>,
    /// Visualizations shown next to the transcript, in order.
    #[serde(default)]
    pub visuals: Vec<Visual>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Visual {
    /// Step-through animation of Rust stack and heap memory. Each step is a
    /// full snapshot after running `line`. Use it for let, mut, shadowing,
    /// moves, Copy, borrows (&, &mut), Box, String, Vec, drops.
    RustMemory {
        /// The Rust snippet being traced.
        code: String,
        /// Snapshots, one per interesting line, in execution order.
        steps: Vec<MemStep>,
        #[serde(default)]
        caption: Option<String>,
    },
    /// Function plot on a cartesian grid, drawn with an animation.
    Plot {
        /// Functions of x. Syntax: + - * / ^, parentheses, implicit
        /// multiplication (2x, 3sin(x)), functions sin cos tan asin acos atan
        /// sinh cosh tanh sqrt abs ln log exp floor ceil sign min max pow,
        /// constants pi and e. Example: "x^2 - 2x + 1".
        #[serde(default)]
        functions: Vec<PlotFn>,
        /// Labelled points to mark, e.g. roots or extrema.
        #[serde(default)]
        points: Vec<PlotPoint>,
        /// Arrows from the origin or from a start point (vectors).
        #[serde(default)]
        vectors: Vec<PlotVector>,
        x_min: f64,
        x_max: f64,
        /// Omit to auto-fit the y range.
        #[serde(default)]
        y_min: Option<f64>,
        #[serde(default)]
        y_max: Option<f64>,
        #[serde(default)]
        caption: Option<String>,
    },
    /// Animated physics simulation with live readouts and play/pause.
    Physics {
        sim: PhysicsSim,
        #[serde(default)]
        caption: Option<String>,
    },
    /// A code listing with optional highlighted lines.
    Code {
        code: String,
        /// Language label, default "rust".
        #[serde(default)]
        language: Option<String>,
        /// 1-based line numbers to highlight.
        #[serde(default)]
        highlight_lines: Vec<u32>,
        #[serde(default)]
        caption: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct MemStep {
    /// 1-based line in `code` that just ran (highlighted).
    #[serde(default)]
    pub line: Option<u32>,
    /// One sentence on what changed in memory at this step.
    pub note: String,
    /// Stack slots alive after this line, top of the function first.
    #[serde(default)]
    pub stack: Vec<StackSlot>,
    /// Heap allocations alive (or just freed) after this line.
    #[serde(default)]
    pub heap: Vec<HeapBlock>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct StackSlot {
    /// Variable name, e.g. "s1". Use the same name across steps so the
    /// animation can track it.
    pub name: String,
    /// Type, e.g. "i32", "String", "&String".
    #[serde(default)]
    pub ty: Option<String>,
    /// Value as shown, e.g. "5", "ptr | len=5 | cap=5", "&s1".
    pub value: String,
    /// Declared with `mut`.
    #[serde(default)]
    pub mutable: bool,
    /// The value was moved out; the slot is shown greyed out and unusable.
    #[serde(default)]
    pub moved: bool,
    /// Id of a heap block this slot points to (draws an arrow).
    #[serde(default)]
    pub points_to_heap: Option<String>,
    /// Name of another stack slot this slot borrows (draws an arrow).
    #[serde(default)]
    pub points_to_slot: Option<String>,
    /// Name of the function frame this slot lives in, default "main".
    #[serde(default)]
    pub frame: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct HeapBlock {
    /// Unique id referenced by `points_to_heap`, e.g. "h1".
    pub id: String,
    /// Contents as shown, e.g. "\"hello\"" or "[1, 2, 3]".
    pub value: String,
    #[serde(default)]
    pub ty: Option<String>,
    /// Memory was just dropped/freed at this step (shown fading out).
    #[serde(default)]
    pub freed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PlotFn {
    /// Expression in x, e.g. "sin(x)" or "0.5x^2".
    pub expr: String,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PlotPoint {
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PlotVector {
    pub dx: f64,
    pub dy: f64,
    /// Start x, default 0.
    #[serde(default)]
    pub x: f64,
    /// Start y, default 0.
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub label: Option<String>,
}

/// SI units throughout (m, s, kg, m/s, degrees for angles).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PhysicsSim {
    /// Projectile motion without air resistance.
    Projectile {
        /// Launch speed in m/s.
        v0: f64,
        /// Launch angle above horizontal, degrees.
        angle_deg: f64,
        /// Launch height in m, default 0.
        #[serde(default)]
        h0: Option<f64>,
        /// Gravity in m/s^2, default 9.81.
        #[serde(default)]
        g: Option<f64>,
    },
    /// Simple pendulum (full nonlinear equation, optional damping).
    Pendulum {
        /// Length in m.
        length: f64,
        /// Initial angle from vertical, degrees.
        angle_deg: f64,
        #[serde(default)]
        g: Option<f64>,
        /// Damping coefficient in 1/s, default 0.
        #[serde(default)]
        damping: Option<f64>,
    },
    /// Mass on a spring (harmonic oscillator), with x(t) trace.
    Spring {
        /// Mass in kg.
        mass: f64,
        /// Spring constant in N/m.
        k: f64,
        /// Initial displacement in m.
        x0: f64,
        /// Damping coefficient c in kg/s, default 0.
        #[serde(default)]
        damping: Option<f64>,
    },
    /// Body orbiting a central mass (scaled units: GM, r0, v0).
    Orbit {
        /// Gravitational parameter, default 1.
        #[serde(default)]
        gm: Option<f64>,
        /// Initial distance, default 1.
        #[serde(default)]
        r0: Option<f64>,
        /// Initial tangential speed; sqrt(gm/r0) gives a circle.
        v0: f64,
    },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct OpenBoardRequest {
    /// Open the board in the default browser even if a tab is already
    /// connected. Default false.
    #[serde(default)]
    pub force_open: bool,
}
