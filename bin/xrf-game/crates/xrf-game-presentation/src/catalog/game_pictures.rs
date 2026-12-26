use std::cell::RefCell;
use std::hash::Hash;

use xrf_collections::HashMap;
use xrf_game_overlay::{OverlayImageLease, OverlayImages};

use crate::catalog::game_picture::GamePicture;
use crate::catalog::game_picture_loader::GamePictureLoader;

/// Pictures made on demand by a worker thread and leased to screens by URI.
///
/// A finished picture shows from the next build, and one no screen draws for a while is released with its texture.
pub(crate) struct GamePictures<K> {
  /// Worker that makes them; `None` shows no pictures.
  loader: Option<GamePictureLoader<K>>,
  pictures: HashMap<K, GamePicture>,
  /// Keys requested since the last update, through a shared borrow.
  asked: RefCell<Vec<K>>,
  /// Number of updates so far, the clock of a picture's last use.
  updates: u64,
}

impl<K> Default for GamePictures<K> {
  fn default() -> Self {
    Self::new(None)
  }
}

impl<K> GamePictures<K> {
  /// Updates a picture is kept after the last build that drew it, about ten seconds.
  const KEEP: u64 = 300;

  pub(crate) fn new(loader: Option<GamePictureLoader<K>>) -> Self {
    Self {
      loader,
      pictures: HashMap::new(),
      asked: RefCell::new(Vec::new()),
      updates: 0,
    }
  }
}

impl<K: Clone + Eq + Hash> GamePictures<K> {
  /// Returns the URI of `key`'s picture, or `None` while it is being made or when it cannot be made.
  ///
  /// The call also requests the picture and keeps it alive, so call it in every build that draws it.
  pub(crate) fn find_uri(&self, key: &K) -> Option<&str> {
    self.asked.borrow_mut().push(key.clone());

    match self.pictures.get(key) {
      Some(GamePicture::Shown { lease, .. }) => Some(lease.get_uri()),
      _ => None,
    }
  }

  /// Updates the pictures for a build: leases finished ones from `images`, requests new ones and releases unused ones.
  pub(crate) fn update(&mut self, images: &OverlayImages) {
    self.updates += 1;

    let Some(loader) = &self.loader else {
      self.asked.get_mut().clear();

      return;
    };

    for answer in loader.take() {
      let lease: Option<OverlayImageLease> = answer.image.and_then(|image| images.lease("item", &image));

      self.pictures.insert(
        answer.key,
        lease.map_or(GamePicture::Failed, |lease| GamePicture::Shown {
          lease,
          used: self.updates,
        }),
      );
    }

    for key in self.asked.get_mut().drain(..) {
      match self.pictures.get_mut(&key) {
        Some(GamePicture::Shown { used, .. }) => *used = self.updates,
        Some(GamePicture::Making | GamePicture::Failed) => {}
        None => {
          if loader.ask(key.clone()) {
            self.pictures.insert(key, GamePicture::Making);
          }
        }
      }
    }

    let updates: u64 = self.updates;

    self.pictures.retain(|_, picture| match picture {
      GamePicture::Shown { used, .. } => updates - *used <= Self::KEEP,
      _ => true,
    });
  }
}
