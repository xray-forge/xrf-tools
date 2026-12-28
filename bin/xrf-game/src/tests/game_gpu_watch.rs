use std::path::PathBuf;
use std::sync::Arc;

use xrf_game_presentation::fixtures::fixture_run::create_run_info;
use xrf_game_presentation::{GameRunContext, GameRunInfo};
use xrf_renderer_contract::{
  RenderBackend, RenderDeviceLoss, RenderDeviceReport, RenderDeviceSink, RenderDlssAvailability,
};

use crate::crash::game_crash_reports::GameCrashReports;
use crate::crash::game_gpu_watch::GameGpuWatch;
use crate::tests::fixtures::temporary_directory;

fn device() -> RenderDeviceReport {
  RenderDeviceReport {
    backend: RenderBackend::D3d12,
    adapter: String::from("NVIDIA GeForce RTX 5080"),
    driver: Some(String::from("NVIDIA 617.14")),
    has_ray_queries: true,
    dlss: RenderDlssAvailability::Unbuilt,
    ray_reconstruction: RenderDlssAvailability::Unbuilt,
  }
}

fn loss() -> RenderDeviceLoss {
  RenderDeviceLoss {
    device: device(),
    reason: String::from("Device is lost, the GPU hung on the application's commands (0x887A0006)"),
    used: Some(3_221_225_472),
    budget: Some(16_106_127_360),
  }
}

fn start(name: &str) -> (GameGpuWatch, PathBuf) {
  let directory: PathBuf = temporary_directory(name);
  let mut info: GameRunInfo = create_run_info();

  info.paths.crashes = Some(directory.clone());

  (GameGpuWatch::new(Arc::new(GameRunContext::new(info))), directory)
}

fn list(directory: &PathBuf) -> Vec<PathBuf> {
  xrf_fs::read_dir(directory).map_or_else(
    |_| Vec::new(),
    |entries| entries.filter_map(Result::ok).map(|entry| entry.path()).collect(),
  )
}

fn read(directory: &PathBuf) -> String {
  let reports: Vec<PathBuf> = list(directory);

  assert_eq!(reports.len(), 1);
  assert!(
    reports[0]
      .extension()
      .is_some_and(|extension| extension == GameCrashReports::GPU_EXTENSION)
  );

  xrf_fs::read_to_string(reports[0].join(GameCrashReports::REPORT_FILE)).expect("the report is read")
}

#[test]
fn reports_a_lost_gpu_and_why_the_renderer_cannot_start_until_it_does() {
  let (watch, directory): (GameGpuWatch, PathBuf) = start("gpu-lost");

  watch.send(Some(&device()));
  watch.start(Ok(()));
  assert!(list(&directory).is_empty(), "a start is no loss");

  watch.lose(&loss());
  watch.send(None);
  // The new device is in use before the renderer can draw on it.
  watch.send(Some(&device()));
  assert!(
    read(&directory).contains(
      "\nThe game lost its GPU: Device is lost, the GPU hung on the application's commands (0x887A0006). It was \
       NVIDIA GeForce RTX 5080 on D3D12, driver NVIDIA 617.14, with 3072 of 15360 MiB in use shortly before. The \
       renderer has not started again.\n\nBuild\n"
    ),
    "{}",
    read(&directory)
  );

  watch.start(Err("No graphics backend starts"));
  assert!(read(&directory).contains(" before. The renderer cannot start again: No graphics backend starts.\n"));

  watch.start(Ok(()));
  assert!(read(&directory).contains(" before. The renderer started again after "));
}

#[test]
fn keeps_a_report_of_each_loss_up_to_the_most_of_a_run() {
  let (watch, directory): (GameGpuWatch, PathBuf) = start("gpu-lost-often");

  for _ in 0..=GameGpuWatch::MOST {
    watch.lose(&loss());
    watch.start(Ok(()));
  }

  assert_eq!(list(&directory).len(), GameGpuWatch::MOST);
}
