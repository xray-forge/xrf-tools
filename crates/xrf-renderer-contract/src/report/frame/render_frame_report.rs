use serde::{Deserialize, Serialize};

use crate::feature::image::resolve::render_antialiasing::RenderAntialiasing;
use crate::report::frame::render_frame_hitch::RenderFrameHitch;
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

/// Cost of a viewport's recent frames, sent a few times a second while it draws.
///
/// The GPU is reported once for all viewports, in `RenderDeviceReport`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderFrameReport {
  /// Presented frames a second over the reported span.
  pub frames_per_second: f32,
  /// Mean time between presented frames, in milliseconds.
  pub frame_time: f32,
  /// Longest time between two presented frames, in milliseconds.
  pub frame_time_max: f32,
  /// Each time between two presented frames in the span, in order, in milliseconds.
  pub frame_times: Vec<f32>,
  /// Slow frames whose cause was found in the span, in order; one is reported a few frames late.
  pub hitches: Vec<RenderFrameHitch>,
  /// Whether the picture was covered in the span, as by a loading view. A span ends where that changes, and what it
  /// counted since the last report is left out.
  pub is_covered: bool,
  /// Mean render thread work a frame in milliseconds, recording and submitting without the waits.
  pub cpu_time: f32,
  /// Render thread work of each frame in the span, in order, in milliseconds.
  pub cpu_times: Vec<f32>,
  /// Mean GPU time of a frame from its first command to its last, in milliseconds.
  ///
  /// It does not depend on pass timing, and is `None` when the device cannot measure it.
  pub gpu_time: Option<f32>,
  /// GPU time of each frame read back in the span, in order, in milliseconds; results arrive a few frames late.
  pub gpu_times: Vec<f32>,
  /// Mean time from reading a frame's camera to the GPU finishing its last command, in milliseconds, or to the end of
  /// the hold that shows a rate-limited frame at an even time.
  ///
  /// It leaves out the present queue and the display's scanout. `None` when the device cannot time frames or match the
  /// GPU's clock to the CPU's, which only D3D12 can.
  pub render_latency: Option<f32>,
  /// Whether NVIDIA Reflex paced the frames at the time of the report.
  pub is_reflex: bool,
  /// Game-to-render latency reported by NVIDIA's driver: mean milliseconds from a frame's simulation start to the GPU
  /// finishing it.
  ///
  /// `None` while Reflex does not pace the frames or the driver has no complete ones yet.
  pub reflex_latency: Option<f32>,
  /// Render thread time a frame by phase, including the wait for the window's image and presenting.
  pub phases: RenderFramePhases,
  /// Render thread cost of each encode group, in recording order.
  pub groups: Vec<RenderGroupCost>,
  /// Width of the drawn picture, in device pixels.
  pub width: u32,
  /// Height of the drawn picture, in device pixels.
  pub height: u32,
  /// Width the scene is rendered at, smaller than `width` when it is upscaled.
  pub render_width: u32,
  /// Height the scene is rendered at.
  pub render_height: u32,
  /// Width the frame is resolved at before it is rescaled to `width`.
  pub output_width: u32,
  /// Height the frame is resolved at before it is rescaled to `height`.
  pub output_height: u32,
  /// Antialiasing in use, which also upscales the frame when it is temporal.
  pub antialiasing: RenderAntialiasing,
  /// Whether DLSS ray reconstruction is in use.
  pub is_ray_reconstructed: bool,
  /// Whether the passes were timed on the GPU over the span.
  pub is_gpu_timed: bool,
  /// GPU cost of each pass in frame order, empty while passes are not timed.
  ///
  /// Copies and acceleration structure builds are missing on devices that only time render and compute passes, such as
  /// Apple's GPUs.
  pub passes: Vec<RenderPassCost>,
  /// Pipelines created on first use since the first frame, each of which stalled a frame; shader reloads are not
  /// counted.
  pub late_pipelines: u32,
  /// Pools and culling of the level's static draws, empty without a level.
  pub static_draws: RenderStaticReport,
  /// Local lights of the level, empty without a level.
  pub lights: RenderLightsReport,
  /// Particle systems of the level, empty without a level.
  pub particles: RenderParticlesReport,
  /// Drawables beside the static scene, such as the grass; empty without a level.
  pub drawables: Vec<RenderDrawableReport>,
  /// Render thread time to put the latest sector into the scene, in milliseconds.
  pub sector_time: f32,
  /// GPU memory in use.
  pub memory: RenderMemoryReport,
  /// Reading of the view's spot meter, a frame or more late, or `None` while metering is off.
  pub meter: Option<RenderMeterReading>,
  /// Frame graph of the latest frame, or `None` before the first.
  pub graph: Option<Box<RenderGraphReport>>,
  /// Long job that the viewport runs, or `None`.
  pub job: Option<RenderViewportJob>,
}
