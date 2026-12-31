use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};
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

const TILES: LevelMapTiles<'static> = LevelMapTiles {
  capture: &CAPTURE,
  stall: Duration::from_millis(200),
  find_failure: &|| None,
};

#[test]
fn returns_no_map_for_a_cancelled_job() {
  let (_sender, events): (Sender<CaptureEvent>, Receiver<CaptureEvent>) = channel();
  let job: JobHandle = JobHandle::inert();

  job.cancel();

  assert!(TILES.receive(&job, &events).unwrap().is_none());
}

#[test]
fn says_why_no_map_came_back() {
  let (sender, events): (Sender<CaptureEvent>, Receiver<CaptureEvent>) = channel();
  let receive_from =
    |tiles: &LevelMapTiles<'_>| -> String { tiles.receive(&JobHandle::inert(), &events).unwrap_err().to_string() };
  let receive = || -> String { receive_from(&TILES) };

  assert!(receive().contains("drew nothing"));
  assert!(
    receive_from(&LevelMapTiles {
      find_failure: &|| Some(String::from("no GPU")),
      ..TILES
    })
    .contains("no GPU")
  );

  // A capture that only waits is heard all the time, and still given up.
  let waiting: Sender<CaptureEvent> = sender.clone();
  let waits: JoinHandle<()> = thread::spawn(move || {
    for _ in 0..30 {
      waiting.send(CaptureEvent::Running).unwrap();
      thread::sleep(Duration::from_millis(10));
    }
  });

  assert!(receive().contains("drew nothing"));
  waits.join().unwrap();

  while events.try_recv().is_ok() {}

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
