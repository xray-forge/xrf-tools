//! Pins what an icon's wait answers for each way its capture can end, and the file it is written as; what the picture
//! holds is `xrf-renderer`'s to pin.

use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use image::RgbaImage;
use xrf_error::XrfError;
use xrf_renderer::CaptureEvent;

use crate::picture::IconPicture;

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

      return IconPicture::receive(&heard, STALL, || None)
        .expect_err("no picture came")
        .to_string();
    }

    let error: String = IconPicture::receive(&heard, STALL, || None)
      .expect_err("no picture came")
      .to_string();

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
fn a_renderer_that_fails_is_told_of_before_the_wait_runs_out() {
  let (sender, heard): (Sender<CaptureEvent>, Receiver<CaptureEvent>) = channel();
  let error: String = IconPicture::receive(&heard, Duration::from_secs(60), || Some(String::from("no GPU")))
    .expect_err("no picture came")
    .to_string();

  drop(sender);

  assert!(error.contains("no GPU"), "{error}");
}

#[test]
fn an_icon_is_the_file_its_name_asks_for() {
  let icon: RgbaImage = RgbaImage::new(8, 4);
  let encode = |name: &str| IconPicture::encode(&icon, Path::new(name)).expect("the icon encodes");

  assert!(encode("wpn_pm.DDS").starts_with(b"DDS "));
  assert!(encode("wpn_pm.png").starts_with(b"\x89PNG"));
}

#[test]
fn an_icon_kept_as_a_png_is_read_back_as_it_was() {
  let icon: RgbaImage = RgbaImage::from_fn(5, 3, |x, y| {
    image::Rgba([x as u8 * 50, y as u8 * 80, 7, (x * y) as u8 * 30])
  });
  let kept: Vec<u8> = IconPicture::encode_png(&icon).expect("the icon encodes");

  assert_eq!(IconPicture::decode_png(&kept).expect("the PNG decodes"), icon);
  assert!(
    IconPicture::decode_png(&kept[..kept.len() / 2]).is_err(),
    "half a file is no icon"
  );
}
