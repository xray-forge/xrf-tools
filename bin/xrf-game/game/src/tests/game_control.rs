use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};

use xrf_error::XrfResult;
use xrf_renderer::RenderCapture;

use crate::control::game_control::GameControl;

#[test]
fn fails_a_capture_by_its_reason_alone() {
  let folder: PathBuf = std::env::temp_dir();
  let (sender, answer): (Sender<XrfResult<RenderCapture>>, Receiver<XrfResult<RenderCapture>>) = mpsc::channel();
  let (_, unanswered): (Sender<XrfResult<RenderCapture>>, Receiver<XrfResult<RenderCapture>>) = mpsc::channel();

  // The renderer gone before it drew a frame.
  drop(sender);

  assert_eq!(
    GameControl::capture(Some(folder.as_path()), answer).err(),
    Some(String::from("the window drew no frame to capture"))
  );
  assert_eq!(
    GameControl::capture(None, unanswered).err(),
    Some(String::from("the game has no folder to write captures to"))
  );
}
