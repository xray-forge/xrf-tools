use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::task::Waker;
use std::time::{Duration, Instant};
use std::{fs, thread};

use serde_json::{Map, Value};
use xrf_error::XrfResult;
use xrf_game_movement::MovementCommand;
use xrf_renderer_contract::RenderCapture;

use crate::input::game_binding_press::GameBindingPress;
use crate::screenshot::file::game_screenshot_directories::GameScreenshotDirectories;
use crate::screenshot::file::game_screenshot_name::GameScreenshotName;
use crate::screenshot::file::game_screenshot_place::GameScreenshotPlace;
use crate::screenshot::file::game_screenshot_png::GameScreenshotPng;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_job::GameScreenshotJob;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::screenshot::game_screenshot_metadata::GameScreenshotMetadata;
use crate::screenshot::game_screenshot_saved::GameScreenshotSaved;
use crate::screenshot::game_screenshot_writer::GameScreenshotWriter;
use crate::tests::fixtures::{
  GameScreenshotJobFixture, SCREENSHOT_TIME, screenshot_frame, screenshot_job, screenshot_metadata,
  temporary_directory, wait_screenshot,
};

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(10);

/// Starts a writer filing screenshots and captures into `directory`, waking nobody.
fn start_writer(directory: &Path) -> GameScreenshotWriter {
  GameScreenshotWriter::start(
    GameScreenshotDirectories {
      screenshots: Some(directory.to_path_buf()),
      captures: Some(directory.to_path_buf()),
    },
    Waker::noop().clone(),
  )
  .expect("the writer's thread starts")
}

/// Returns the sorted file names in `directory`; empty when it was never created.
fn list_files(directory: &Path) -> Vec<String> {
  let mut names: Vec<String> = fs::read_dir(directory)
    .map(|entries| {
      entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
    })
    .unwrap_or_default();

  names.sort();
  names
}

#[test]
fn a_screenshot_is_named_by_its_level_and_local_time() {
  let name: GameScreenshotName = GameScreenshotName {
    place: GameScreenshotPlace::Screenshots,
    time: SCREENSHOT_TIME,
    level: Some(String::from("zaton")),
  };

  assert_eq!(name.format_file_name(1), "ss_2026-11-30_14-03-22_(zaton).png");
  assert_eq!(name.format_file_name(2), "ss_2026-11-30_14-03-22_(zaton)-2.png");

  let capture: GameScreenshotName = GameScreenshotName {
    place: GameScreenshotPlace::Captures,
    time: SCREENSHOT_TIME,
    level: None,
  };

  assert_eq!(
    capture.format_file_name(1),
    "capture_2026-11-30_14-03-22.png",
    "the load names no level"
  );

  let escaping: GameScreenshotName = GameScreenshotName {
    level: Some(String::from("../l01 escape")),
    ..name
  };

  assert_eq!(
    escaping.format_file_name(1),
    "ss_2026-11-30_14-03-22_(___l01_escape).png",
    "no level's name reaches outside the directory"
  );
}

#[test]
fn two_screenshots_in_one_second_never_replace_each_other() {
  let directory: PathBuf = temporary_directory("screenshot-names");
  let name: GameScreenshotName = GameScreenshotName {
    place: GameScreenshotPlace::Screenshots,
    time: SCREENSHOT_TIME,
    level: Some(String::from("zaton")),
  };
  let first: PathBuf = name.write(&directory, b"first").expect("written");
  let second: PathBuf = name.write(&directory, b"second").expect("written");

  assert_eq!(
    list_files(&directory),
    [
      "ss_2026-11-30_14-03-22_(zaton)-2.png",
      "ss_2026-11-30_14-03-22_(zaton).png"
    ],
    "two names and no staged file left beside them"
  );
  assert_eq!(fs::read(&first).expect("read"), b"first");
  assert_eq!(fs::read(&second).expect("read"), b"second");

  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn a_screenshot_carries_its_metadata_in_one_text_chunk_read_back_whole() {
  let directory: PathBuf = temporary_directory("screenshot-metadata");
  let writer: GameScreenshotWriter = start_writer(&directory);
  let GameScreenshotJobFixture { job, frame, answer } =
    screenshot_job(GameScreenshotKind::Clean, GameScreenshotPlace::Screenshots);
  let written: Value = serde_json::to_value(&job.metadata).expect("the metadata as JSON");

  writer.write(job);
  frame.send(Ok(screenshot_frame(4, 3))).expect("the writer waits for it");

  let saved: GameScreenshotSaved = wait_screenshot(&answer, WAIT).expect("saved");
  let bytes: Vec<u8> = fs::read(&saved.path).expect("the file is there once answered");
  let read: Value = GameScreenshotPng::read_metadata(&bytes).expect("one xrf-game text chunk");
  let read_fields: &Map<String, Value> = read.as_object().expect("an object");
  let written_fields: &Map<String, Value> = written.as_object().expect("an object");

  // Field for field, nulls present: nothing written is lost and nothing more is read.
  assert_eq!(read_fields.len(), written_fields.len());

  for (field, value) in written_fields {
    assert_eq!(read_fields.get(field), Some(value), "{field}");
  }

  assert_eq!(read["kind"], "clean");
  assert_eq!(read["isDeveloperLayerShown"], false);
  assert_eq!(read["isDrawnShown"], false);
  assert!(read["drawnWidthPx"].is_null() && read["frameReportAbsent"].is_string());
  assert_eq!(saved.metadata, written, "the answer carries what the file does");
  assert_eq!((saved.width_px, saved.height_px), (4, 3));
  assert_eq!(saved.size_bytes, bytes.len() as u64);
  assert!(
    GameScreenshotPng::is_srgb(&bytes),
    "tagged as the display-encoded sRGB it is"
  );

  drop(writer);
  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn the_writer_refuses_a_ninth_shot_while_eight_are_written() {
  let directory: PathBuf = temporary_directory("screenshot-full");
  let writer: GameScreenshotWriter = start_writer(&directory);
  // Their frames held back, every job waits.
  let held: Vec<GameScreenshotJobFixture> = (0..GameScreenshotWriter::MOST_PENDING)
    .map(|_| screenshot_job(GameScreenshotKind::Tools, GameScreenshotPlace::Captures))
    .collect();
  let mut frames: Vec<Sender<XrfResult<RenderCapture>>> = Vec::new();
  let mut waiting: Vec<Receiver<GameScreenshotAnswer>> = Vec::new();

  for GameScreenshotJobFixture { job, frame, answer } in held {
    assert_eq!(writer.check_room(), None);
    writer.write(job);
    frames.push(frame);
    waiting.push(answer);
  }

  let refusal: String = writer.check_room().expect("full");
  let GameScreenshotJobFixture { job, answer, .. } =
    screenshot_job(GameScreenshotKind::Tools, GameScreenshotPlace::Captures);

  writer.write(job);

  assert_eq!(
    answer.recv_timeout(WAIT).expect("refused at once"),
    Err(refusal.clone()),
    "refused with its reason, never queued"
  );
  assert!(
    refusal.starts_with("8 screenshots are still being written"),
    "{refusal}"
  );

  for answer in &waiting {
    assert!(answer.try_recv().is_err(), "the eight still wait for their frames");
  }

  drop(writer);
  drop(frames);
  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn the_writer_ends_with_the_game_answering_what_waits_and_leaving_no_temporary_file() {
  let directory: PathBuf = temporary_directory("screenshot-end");
  let writer: GameScreenshotWriter = start_writer(&directory);
  let GameScreenshotJobFixture {
    job: drawn,
    frame: drawn_frame,
    answer: drawn_answer,
  } = screenshot_job(GameScreenshotKind::Clean, GameScreenshotPlace::Screenshots);
  let GameScreenshotJobFixture {
    job: undrawn,
    frame: _undrawn_frame,
    answer: undrawn_answer,
  } = screenshot_job(GameScreenshotKind::Clean, GameScreenshotPlace::Screenshots);

  writer.write(drawn);
  drawn_frame
    .send(Ok(screenshot_frame(2, 2)))
    .expect("the writer waits for it");
  writer.write(undrawn);

  // Dropped on a thread of its own, so a writer that never ends fails the test rather than hanging it.
  let (ended, end): (Sender<()>, Receiver<()>) = mpsc::channel();
  let started: Instant = Instant::now();

  thread::spawn(move || {
    drop(writer);
    let _ = ended.send(());
  });
  end.recv_timeout(WAIT).expect("the writer ends with the game");

  assert!(
    started.elapsed() < GameScreenshotJob::FRAME_WAIT,
    "no job waited out its frame"
  );
  assert!(
    wait_screenshot(&drawn_answer, WAIT).is_ok(),
    "a frame that came is written"
  );
  assert_eq!(
    wait_screenshot(&undrawn_answer, WAIT),
    Err(String::from("the game ended before the frame was drawn"))
  );
  assert_eq!(
    list_files(&directory),
    ["ss_2026-11-30_14-03-22_(zaton).png"],
    "the one written, and no staged file"
  );

  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn the_writer_answers_a_frame_that_never_came_after_its_wait() {
  let directory: PathBuf = temporary_directory("screenshot-late");
  let writer: GameScreenshotWriter = start_writer(&directory);
  let GameScreenshotJobFixture {
    mut job,
    frame: _frame,
    answer,
  } = screenshot_job(GameScreenshotKind::Tools, GameScreenshotPlace::Captures);

  // Asked a whole wait ago, as a minimised window that draws nothing leaves it.
  job.asked = Instant::now()
    .checked_sub(GameScreenshotJob::FRAME_WAIT)
    .expect("the clock runs long enough");
  writer.write(job);

  assert_eq!(
    wait_screenshot(&answer, WAIT),
    Err(String::from("the window drew no frame to take in 10 s"))
  );
  assert!(list_files(&directory).is_empty(), "nothing written");

  drop(writer);
}

#[test]
fn a_frame_that_came_while_other_shots_were_written_is_taken_however_late_the_writer_reaches_it() {
  let directory: PathBuf = temporary_directory("screenshot-queued");
  let writer: GameScreenshotWriter = start_writer(&directory);
  let GameScreenshotJobFixture { mut job, frame, answer } =
    screenshot_job(GameScreenshotKind::Clean, GameScreenshotPlace::Screenshots);

  // Drawn as asked, but reached by the writer only past the wait, as a burst's last waits behind the others' encoding.
  frame.send(Ok(screenshot_frame(2, 2))).expect("held for the writer");
  job.asked = Instant::now()
    .checked_sub(GameScreenshotJob::FRAME_WAIT)
    .expect("the clock runs long enough");
  writer.write(job);

  assert!(wait_screenshot(&answer, WAIT).is_ok(), "written");

  drop(writer);
  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn the_screenshot_key_takes_a_clean_shot_with_tools_mode_off_and_a_tools_shot_with_it_on() {
  let press: GameBindingPress = GameBindingPress::Screenshot;

  assert_eq!(
    GameScreenshotKind::of_key(press, false, false),
    Some(GameScreenshotKind::Clean)
  );
  assert_eq!(
    GameScreenshotKind::of_key(press, false, true),
    Some(GameScreenshotKind::Tools)
  );
  assert_eq!(
    GameScreenshotKind::of_key(press, true, true),
    None,
    "the open drawer's line has the keyboard"
  );
  assert_eq!(
    GameScreenshotKind::of_key(GameBindingPress::Movement(MovementCommand::ToggleMode), false, false),
    None,
    "another binding's press is no shot"
  );
}

#[test]
fn a_screenshot_s_metadata_names_every_number_s_unit() {
  let mut metadata: GameScreenshotMetadata = screenshot_metadata(GameScreenshotKind::Tools);

  // Every size known, as once the renderer reported a frame.
  metadata.drawn_width_px = Some(3840);
  metadata.drawn_height_px = Some(2160);
  metadata.render_width_px = Some(1920);
  metadata.render_height_px = Some(1080);

  let written: Value = serde_json::to_value(metadata).expect("JSON");
  let units: [&str; 3] = ["Px", "Ms", "S"];
  // Plainly a tick, a seed and game seconds a real second, as the status read names them.
  let plain: [&str; 3] = ["tick", "seed", "timeFactor"];

  for (field, value) in written.as_object().expect("an object") {
    if value.is_number() {
      assert!(
        plain.contains(&field.as_str()) || units.iter().any(|unit| field.ends_with(unit)),
        "{field} names no unit"
      );
    }
  }
}
