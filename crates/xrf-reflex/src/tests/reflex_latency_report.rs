use crate::nvapi::nv_latency_result_params::NvLatencyResultParams;
use crate::reflex_latency_report::ReflexLatencyReport;

#[test]
fn means_the_game_to_render_latency_over_the_frames_the_driver_has_whole() {
  #[expect(
    unsafe_code,
    reason = "zeroes are a valid value of the plain struct of integers and bytes"
  )]
  // SAFETY: as the reason says.
  let mut result: Box<NvLatencyResultParams> = Box::new(unsafe { std::mem::zeroed() });

  assert_eq!(ReflexLatencyReport::of_nvapi(&result), None);

  // Two complete frames of 20 and 24 ms, one the GPU has not finished, and one that never began.
  for (index, (start, end)) in [(1_000, 21_000), (30_000, 54_000), (60_000, 0), (0, 70_000)]
    .into_iter()
    .enumerate()
  {
    let frame = &mut result.frame_report[60 + index];

    frame.frame_id = 100 + index as u64;
    frame.sim_start_time = start;
    frame.gpu_render_end_time = end;
  }

  assert_eq!(
    ReflexLatencyReport::of_nvapi(&result),
    Some(ReflexLatencyReport {
      frames: 2,
      game_to_render_latency: 22.0,
    })
  );
}
