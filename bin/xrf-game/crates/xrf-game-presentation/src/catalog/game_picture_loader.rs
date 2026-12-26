use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use xrf_game_overlay::OverlayImage;

/// Worker thread that makes pictures in request order. Once dropped, it finishes the current picture and ends.
pub(crate) struct GamePictureLoader<K> {
  asks: Sender<K>,
  answers: Receiver<GamePictureAnswer<K>>,
}

/// Finished picture, or `None` when it could not be made.
pub(crate) struct GamePictureAnswer<K> {
  pub(crate) key: K,
  pub(crate) image: Option<OverlayImage>,
}

impl<K: Send + 'static> GamePictureLoader<K> {
  /// Starts the worker on a thread called `name`, or logs and returns `None` when the thread does not start.
  ///
  /// `make` creates each picture and logs its own failures.
  pub(crate) fn start(name: &str, mut make: impl FnMut(&K) -> Option<OverlayImage> + Send + 'static) -> Option<Self> {
    let (asks, asked): (Sender<K>, Receiver<K>) = mpsc::channel();
    let (answer, answers): (Sender<GamePictureAnswer<K>>, Receiver<GamePictureAnswer<K>>) = mpsc::channel();

    thread::Builder::new()
      .name(String::from(name))
      .spawn(move || {
        for key in asked {
          let image: Option<OverlayImage> = make(&key);

          if answer.send(GamePictureAnswer { key, image }).is_err() {
            return;
          }
        }
      })
      .inspect_err(|error| log::warn!("The thread '{name}' did not start, so its pictures show as missing: {error}"))
      .ok()?;

    Some(Self { asks, answers })
  }
}

impl<K> GamePictureLoader<K> {
  /// Requests the picture of `key`, returning false once the worker has stopped.
  pub(crate) fn ask(&self, key: K) -> bool {
    self.asks.send(key).is_ok()
  }

  /// Takes the answers since the last call.
  pub(crate) fn take(&self) -> impl Iterator<Item = GamePictureAnswer<K>> + '_ {
    self.answers.try_iter()
  }
}
