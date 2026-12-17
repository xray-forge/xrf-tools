use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use xrf_game_overlay::OverlayImage;

/// The worker thread making pictures in the order asked, ending as it is dropped, the one at hand finished first.
pub(crate) struct GamePictureLoader<K> {
  asks: Sender<K>,
  answers: Receiver<GamePictureAnswer<K>>,
}

/// A picture made, or none where it could not be.
pub(crate) struct GamePictureAnswer<K> {
  pub(crate) key: K,
  pub(crate) image: Option<OverlayImage>,
}

impl<K: Send + 'static> GamePictureLoader<K> {
  /// Starts the worker on a thread called `name`, each picture made by `make`, which says itself why one cannot be;
  /// `None`, logged, when the thread does not start.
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
  /// Asks for `key`'s picture; false once the worker stopped.
  pub(crate) fn ask(&self, key: K) -> bool {
    self.asks.send(key).is_ok()
  }

  /// Takes the answers since the last take.
  pub(crate) fn take(&self) -> impl Iterator<Item = GamePictureAnswer<K>> + '_ {
    self.answers.try_iter()
  }
}
