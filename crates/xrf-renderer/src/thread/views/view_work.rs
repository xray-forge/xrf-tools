use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::timing::frame_phases::FramePhases;
use crate::shader::shader_library::ShaderLibrary;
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
