use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use xrf_error::XrfError;
use xrf_job::JobHandle;
use xrf_renderer::CaptureEvent;
use xrf_renderer_contract::RenderMapCapture;

use crate::picture::LevelMapTiles;

const CAPTURE: RenderMapCapture = RenderMapCapture {
  min_x: 0.0,
  min_z: 0.0,
  max_x: 8.0,
  max_z: 8.0,
  bottom: 0.0,
  top: 1.0,
  width: 8,
  height: 8,
  supersampling: 1,
  settle_frames: 1,
  is_grassed: false,
};

const STALL: Duration = Duration::from_millis(200);

#[test]
fn returns_no_map_for_a_cancelled_job() {
  let (_sender, events): (Sender<CaptureEvent>, Receiver<CaptureEvent>) = channel();
  let job: JobHandle = JobHandle::inert();

  job.cancel();

  assert!(
    LevelMapTiles::receive(&job, &events, &CAPTURE, STALL)
      .unwrap()
      .is_none()
  );
}

#[test]
fn says_why_no_map_came_back() {
  let (sender, events): (Sender<CaptureEvent>, Receiver<CaptureEvent>) = channel();
  let receive = || -> String {
    LevelMapTiles::receive(&JobHandle::inert(), &events, &CAPTURE, STALL)
      .unwrap_err()
      .to_string()
  };

  assert!(receive().contains("drew nothing"));

  sender
    .send(CaptureEvent::Stopped {
      error: XrfError::invalid("the device was lost"),
    })
    .unwrap();
  assert!(receive().contains("the device was lost"));

  sender.send(CaptureEvent::Finished).unwrap();
  assert!(receive().contains("no tiles"));

  drop(sender);
  assert!(receive().contains("stopped before"));
}
