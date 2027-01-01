use xrf_renderer_core::FrameEncoder;
use xrf_renderer_features::ShaderLibrary;
use xrf_renderer_scene::{FramePhases, TimeSliceScheduler};

use crate::thread::gpu::gpu_state::GpuState;

/// Resources for readying a frame's views: the GPU, the shaders, the frame's encoder, the time slicing scheduler, and
/// the phases that loading and preparing are timed in.
pub(crate) struct ViewWork<'w> {
  pub gpu: &'w mut GpuState,
  pub shaders: &'w ShaderLibrary,
  pub encoder: &'w mut FrameEncoder,
  pub time_slicer: &'w mut TimeSliceScheduler,
  pub phases: &'w mut FramePhases,
}
