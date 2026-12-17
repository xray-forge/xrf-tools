use serde::{Deserialize, Serialize};

use crate::feature::image::resolve::render_antialiasing::RenderAntialiasing;
use crate::report::frame::render_frame_phases::RenderFramePhases;
use crate::report::frame::render_group_cost::RenderGroupCost;
use crate::report::frame::render_memory_report::RenderMemoryReport;
use crate::report::frame::render_pass_cost::RenderPassCost;
use crate::report::frame::render_viewport_job::RenderViewportJob;
use crate::report::graph::render_graph_report::RenderGraphReport;
use crate::report::scene::render_drawable_report::RenderDrawableReport;
use crate::report::scene::render_lights_report::RenderLightsReport;
use crate::report::scene::render_meter_reading::RenderMeterReading;
use crate::report::scene::render_particles_report::RenderParticlesReport;
use crate::report::scene::render_static_report::RenderStaticReport;

/// What a viewport's recent frames cost, reported a few times a second while it draws. The GPU drawing them is the
/// renderer's `RenderDeviceReport`, the same for every viewport.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderFrameReport {
  /// Frames presented a second over the reported span.
  pub frames_per_second: f32,
  /// Mean milliseconds between presented frames.
  pub frame_time: f32,
  /// Longest milliseconds between two presented frames.
  pub frame_time_max: f32,
  /// Milliseconds between each two presented frames over the span, in order.
  pub frame_times: Vec<f32>,
  /// Mean milliseconds of the render thread's own work a frame: recording and submitting, not waiting.
  pub cpu_time: f32,
  /// Milliseconds of the render thread's own work each frame over the span, in order.
  pub cpu_times: Vec<f32>,
  /// Mean milliseconds the GPU spent on a frame from its first command to its last, whether or not its passes are
  /// timed; none where the device cannot time it.
  pub gpu_time: Option<f32>,
  /// Milliseconds the GPU spent on each frame read back over the span, in order; each comes back a few frames late.
  pub gpu_times: Vec<f32>,
  /// Mean render latency over the frames read back: milliseconds from a frame's camera read to the GPU finishing its
  /// last command, so the render thread's work, the queue and the GPU's, never the present queue or the display's
  /// scanout; none where the GPU's clock cannot be placed on the CPU's (D3D12 alone can) or the device cannot time it.
  pub render_latency: Option<f32>,
  /// Whether NVIDIA Reflex paced the frames when the span was reported.
  pub is_reflex: bool,
  /// NVIDIA's game-to-render latency from the driver's report of its recent frames: mean milliseconds from a frame's
  /// simulation start, its sleep done, to the GPU finishing it; none while Reflex does not pace the frames or before
  /// the driver has whole ones.
  pub reflex_latency: Option<f32>,
  /// Where the render thread's time goes a frame, waiting for the window's image and presenting included.
  pub phases: RenderFramePhases,
  /// What each encode group cost the render thread a frame, in the order the frame records them.
  pub groups: Vec<RenderGroupCost>,
  /// Drawn width, in device pixels.
  pub width: u32,
  /// Drawn height, in device pixels.
  pub height: u32,
  /// The scene's width as rendered, smaller than the drawn one where it is upscaled.
  pub render_width: u32,
  /// And its height.
  pub render_height: u32,
  /// The width the frame is resolved at before it is rescaled to the drawn one.
  pub output_width: u32,
  /// And its height.
  pub output_height: u32,
  /// What smooths the frame, and upscales it where it resolves temporally.
  pub antialiasing: RenderAntialiasing,
  /// Whether DLSS reconstructs rays as it upscales the frame.
  pub is_ray_reconstructed: bool,
  /// Whether its passes were timed on the GPU over the span.
  pub is_gpu_timed: bool,
  /// What each pass cost on the GPU, in frame order; none while untimed. Copies and structure builds are left out where
  /// the device stamps passes' own ends alone, as Apple's GPUs do.
  pub passes: Vec<RenderPassCost>,
  /// Pipelines made on first use since the renderer drew its first frame, each stalling the frame that asked for it;
  /// those a shader reload makes again are not counted.
  pub late_pipelines: u32,
  /// The level's static draws' pools and cull, empty without a level.
  pub static_draws: RenderStaticReport,
  /// The level's local lights, empty without a level.
  pub lights: RenderLightsReport,
  /// The level's particle systems, empty without a level.
  pub particles: RenderParticlesReport,
  /// Each drawable kind beside the static scene the view holds, the grass among them; none without a level.
  pub drawables: Vec<RenderDrawableReport>,
  /// Milliseconds the last sector taken in took to put into the scene, on the render thread.
  pub sector_time: f32,
  /// What the renderer holds on the GPU.
  pub memory: RenderMemoryReport,
  /// What the view's spot meter read, a frame or more late; none while it does not meter.
  pub meter: Option<RenderMeterReading>,
  /// What the frame graph made of its latest frame, none before its first.
  pub graph: Option<Box<RenderGraphReport>>,
  /// The long job the viewport runs, if any.
  pub job: Option<RenderViewportJob>,
}
