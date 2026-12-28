use std::process::{Command, Output};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use xrf_renderer_contract::{RenderCapture, RenderDeviceLoss, RenderDeviceReport, RenderDeviceSink};

use crate::tests::support::test_context::create_test_context;
use crate::tests::thread::fixtures::{START, WAIT, capture, open_viewport_with, wait_for_helper};
use crate::thread::queue::render_command::RenderCommand;
use crate::thread::queue::render_queue::RenderQueue;

#[derive(Clone, Debug, PartialEq)]
enum Word {
  Device,
  NoDevice,
  Lost { reason: String, is_same_device: bool },
  Started,
  Failed(String),
}

/// Words of the renderer about its device, without the repeated ones: DLSS that finishes starting repeats the device.
#[derive(Default)]
struct Heard {
  words: Mutex<Vec<Word>>,
  device: Mutex<Option<RenderDeviceReport>>,
}

impl Heard {
  fn hear(&self, word: Word) {
    let mut words = self.words.lock().unwrap_or_else(PoisonError::into_inner);

    if word != Word::Device || words.last().is_none_or(|last| *last == Word::NoDevice) {
      words.push(word);
    }
  }
}

impl RenderDeviceSink for Heard {
  fn send(&self, device: Option<&RenderDeviceReport>) {
    *self.device.lock().unwrap_or_else(PoisonError::into_inner) = device.cloned();
    self.hear(if device.is_some() { Word::Device } else { Word::NoDevice });
  }

  fn lose(&self, loss: &RenderDeviceLoss) {
    let is_same_device: bool =
      self.device.lock().unwrap_or_else(PoisonError::into_inner).as_ref() == Some(&loss.device);

    self.hear(Word::Lost {
      reason: loss.reason.clone(),
      is_same_device,
    });
  }

  fn start(&self, outcome: Result<(), &str>) {
    self.hear(outcome.map_or_else(|reason| Word::Failed(String::from(reason)), |()| Word::Started));
  }
}

// Direct3D 12 shares one device per graphics card within a process, so removing it breaks every test running beside
// this one. The loss gets a process of its own.
#[test]
fn tells_of_a_lost_gpu_and_draws_the_level_again_after_it() {
  if create_test_context("to lose").is_none() {
    return;
  }

  let (_, child): (&str, &str) = concat!(module_path!(), "::loses_the_gpu_of_its_process")
    .split_once("::")
    .expect("a path within the crate");
  let output: Output = Command::new(std::env::current_exe().expect("this executable"))
    .args([child, "--exact", "--ignored", "--test-threads=1"])
    .output()
    .expect("the child test runs");
  let told: String = format!(
    "{}{}",
    String::from_utf8_lossy(&output.stdout),
    String::from_utf8_lossy(&output.stderr)
  );

  assert!(output.status.success() && told.contains("1 passed"), "{told}");
}

#[test]
#[ignore = "run in its own process by `tells_of_a_lost_gpu_and_draws_the_level_again_after_it`"]
fn loses_the_gpu_of_its_process() {
  let heard: Arc<Heard> = Arc::default();
  let queue: RenderQueue = open_viewport_with(Arc::default(), |queue| {
    queue.with_device_sink(Arc::clone(&heard) as Arc<dyn RenderDeviceSink>)
  });
  let drawn: RenderCapture = capture(&queue, START).expect("a frame captured");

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

  let words: Vec<Word> = heard.words.lock().unwrap_or_else(PoisonError::into_inner).clone();
  let [
    Word::Device,
    Word::Started,
    Word::Lost {
      reason,
      is_same_device: true,
    },
    Word::NoDevice,
    Word::Device,
    Word::Started,
  ] = words.as_slice()
  else {
    panic!("the device is told of from its start to the next: {words:?}");
  };

  // Direct3D's code of a removed device, where it is the one that removed it.
  assert!(
    reason == "the device was destroyed" || reason.contains("0x887A0005"),
    "{reason}"
  );

  wait_for_helper(&queue);
  queue.stop(WAIT);
}
