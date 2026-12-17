//! Pins what an icon's wait answers for each way its capture can end, and the file it is written as; what the picture
//! holds is `xrf-renderer`'s to pin.

use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use image::RgbaImage;
use xrf_error::XrfError;
use xrf_renderer::CaptureEvent;

use crate::icon::VisualIcon;

const STALL: Duration = Duration::from_millis(1);

#[test]
fn says_why_an_icon_never_came() {
  let refused = |events: Vec<CaptureEvent>, is_gone: bool| -> String {
    let (sender, heard): (Sender<CaptureEvent>, Receiver<CaptureEvent>) = channel();

    for event in events {
      sender.send(event).expect("the receiver is held");
    }

    if is_gone {
      drop(sender);

      return VisualIcon::receive(&heard, STALL).expect_err("no picture came");
    }

    let error: String = VisualIcon::receive(&heard, STALL).expect_err("no picture came");

    drop(sender);

    error
  };
  let stopped: CaptureEvent = CaptureEvent::Stopped {
    error: XrfError::invalid("the object shows nothing"),
  };

  assert!(refused(vec![CaptureEvent::Progress { drawn: 0, total: 1 }, stopped], false).contains("shows nothing"));
  assert!(refused(vec![CaptureEvent::Finished], false).contains("no picture"));
  assert!(refused(Vec::new(), false).contains("drew no icon"));
  assert!(refused(Vec::new(), true).contains("stopped before"));
}

#[test]
fn an_icon_is_the_file_its_name_asks_for() {
  let icon: RgbaImage = RgbaImage::new(8, 4);
  let encode = |name: &str| VisualIcon::encode(&icon, Path::new(name)).expect("the icon encodes");

  assert!(encode("wpn_pm.DDS").starts_with(b"DDS "));
  assert!(encode("wpn_pm.png").starts_with(b"\x89PNG"));
}
