use std::time::{Duration, Instant};

use xrf_game_overlay::{OverlayImage, OverlayImages};

use crate::catalog::game_picture_loader::GamePictureLoader;
use crate::catalog::game_pictures::GamePictures;

/// Updates `pictures` until `is_met`, giving their worker time to answer.
fn update_until(
  pictures: &mut GamePictures<&'static str>,
  images: &OverlayImages,
  is_met: impl Fn(&GamePictures<&'static str>) -> bool,
) -> bool {
  let start: Instant = Instant::now();

  while start.elapsed() < Duration::from_secs(10) {
    pictures.update(images);

    if is_met(pictures) {
      return true;
    }

    std::thread::sleep(Duration::from_millis(1));
  }

  false
}

#[test]
fn a_picture_shows_once_made_and_is_let_go_once_unasked() {
  let images: OverlayImages = OverlayImages::new(&egui::Context::default());
  let mut pictures: GamePictures<&'static str> =
    GamePictures::new(GamePictureLoader::start("pictures-test", |key: &&'static str| {
      (*key != "broken").then(|| OverlayImage {
        width: 1,
        height: 1,
        rgba: vec![255; 4],
      })
    }));

  assert_eq!(pictures.find_uri(&"broken"), None, "only asked for");
  assert_eq!(pictures.find_uri(&"shown"), None);
  assert!(update_until(&mut pictures, &images, |pictures| pictures
    .find_uri(&"shown")
    .is_some()));
  assert_eq!(pictures.find_uri(&"broken"), None, "never shown, as it was not made");

  // Ten seconds of builds, and then some, that draw it no more.
  for _ in 0..302 {
    pictures.update(&images);
  }

  assert_eq!(pictures.find_uri(&"shown"), None);
}

#[test]
fn without_a_worker_nothing_shows() {
  let images: OverlayImages = OverlayImages::new(&egui::Context::default());
  let mut pictures: GamePictures<&'static str> = GamePictures::default();

  pictures.find_uri(&"shown");
  pictures.update(&images);

  assert_eq!(pictures.find_uri(&"shown"), None);
}
