//! Pins what an icon's wait answers for each way its capture can end; what the picture holds is `xrf-renderer`'s to pin.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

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
