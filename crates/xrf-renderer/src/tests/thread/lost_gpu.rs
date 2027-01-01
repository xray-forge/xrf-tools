use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use xrf_renderer_contract::{RenderCapture, RenderDeviceLoss, RenderDeviceReport, RenderDeviceSink};
use xrf_renderer_scene::fixtures::test_context::create_test_context;
use xrf_renderer_scene::fixtures::test_process::run_in_own_process;

use crate::tests::thread::fixtures::{START, WAIT, capture, open_viewport_with, wait_for_helper};
use crate::thread::queue::render_command::RenderCommand;
use crate::thread::queue::render_queue::RenderQueue;

#[derive(Clone, Debug, PartialEq)]
enum DeviceEvent {
  Reported,
  Cleared,
  Lost { reason: String, is_same_device: bool },
  Started,
  Failed(String),
}

/// Events of the renderer's device in order, without repeated reports, as DLSS that finishes starting repeats one.
#[derive(Default)]
struct DeviceEventRecorder {
  events: Mutex<Vec<DeviceEvent>>,
  device: Mutex<Option<RenderDeviceReport>>,
}

impl DeviceEventRecorder {
  fn record(&self, event: DeviceEvent) {
    let mut events = self.events.lock().unwrap_or_else(PoisonError::into_inner);

    if event != DeviceEvent::Reported || events.last().is_none_or(|last| *last == DeviceEvent::Cleared) {
      events.push(event);
    }
  }
}

impl RenderDeviceSink for DeviceEventRecorder {
  fn send(&self, device: Option<&RenderDeviceReport>) {
    *self.device.lock().unwrap_or_else(PoisonError::into_inner) = device.cloned();
    self.record(if device.is_some() {
      DeviceEvent::Reported
    } else {
      DeviceEvent::Cleared
    });
  }

  fn lose(&self, loss: &RenderDeviceLoss) {
    let is_same_device: bool =
      self.device.lock().unwrap_or_else(PoisonError::into_inner).as_ref() == Some(&loss.device);

    self.record(DeviceEvent::Lost {
      reason: loss.reason.clone(),
      is_same_device,
    });
  }

  fn start(&self, outcome: Result<(), &str>) {
    self.record(outcome.map_or_else(
      |reason| DeviceEvent::Failed(String::from(reason)),
      |()| DeviceEvent::Started,
    ));
  }
}

// Direct3D 12 shares one device per graphics card within a process, so removing it breaks every test running beside
// this one. The loss gets a process of its own.
#[test]
fn tells_of_a_lost_gpu_and_draws_the_level_again_after_it() {
  if create_test_context("to lose").is_none() {
    return;
  }

  run_in_own_process(concat!(module_path!(), "::loses_the_gpu_of_its_process"), &[]);
}

#[test]
#[ignore = "run in its own process by `tells_of_a_lost_gpu_and_draws_the_level_again_after_it`"]
fn loses_the_gpu_of_its_process() {
  let recorder: Arc<DeviceEventRecorder> = Arc::default();
  let queue: RenderQueue = open_viewport_with(Arc::default(), |queue| {
    queue.with_device_sink(Arc::clone(&recorder) as Arc<dyn RenderDeviceSink>)
  });
  let drawn: RenderCapture = capture(&queue, START).expect("a frame captured");
  let device: RenderDeviceReport = queue.describe_device().expect("the device that drew");

  queue.send(RenderCommand::LoseGpu);

  let lost: Instant = Instant::now();
  // A frame during the loss returns an error.
  let again: RenderCapture = loop {
    match capture(&queue, START) {
      Ok(capture) => break capture,
      Err(error) => assert!(lost.elapsed() < START, "still not drawn: {error}"),
    }
  };

  assert_eq!((again.width, again.height), (drawn.width, drawn.height));

  let restarted: RenderDeviceReport = queue.describe_device().expect("the device that drew again");

  assert_eq!(
    (restarted.backend, restarted.adapter),
    (device.backend, device.adapter),
    "the lost GPU starts again, and none in its place"
  );

  let events: Vec<DeviceEvent> = recorder.events.lock().unwrap_or_else(PoisonError::into_inner).clone();
  let [
    DeviceEvent::Reported,
    DeviceEvent::Started,
    DeviceEvent::Lost {
      reason,
      is_same_device: true,
    },
    DeviceEvent::Cleared,
    DeviceEvent::Reported,
    DeviceEvent::Started,
  ] = events.as_slice()
  else {
    panic!("the device is told of from its start to the next: {events:?}");
  };

  // Direct3D's code of a removed device, where it is the one that removed it.
  assert!(
    reason == "the device was destroyed" || reason.contains("0x887A0005"),
    "{reason}"
  );

  wait_for_helper(&queue);
  queue.stop(WAIT);
}
