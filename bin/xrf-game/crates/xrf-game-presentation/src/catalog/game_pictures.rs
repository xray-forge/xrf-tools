use std::cell::RefCell;
use std::hash::Hash;

use xrf_collections::HashMap;
use xrf_game_overlay::{OverlayImageLease, OverlayImages};

use crate::catalog::game_picture::GamePicture;
use crate::catalog::game_picture_loader::GamePictureLoader;

/// Pictures as screens show them, by what each is of: a screen asks for one's URI as it draws, and one not made yet is
/// asked of a worker thread and leased as it comes, shown from the next build. One no screen drew for a while is let
/// go, its texture freed.
pub(crate) struct GamePictures<K> {
  /// The worker making them; `None` shows none.
  loader: Option<GamePictureLoader<K>>,
  pictures: HashMap<K, GamePicture>,
  /// Those asked for since the last update, by screens holding the pictures shared.
  asked: RefCell<Vec<K>>,
  /// Updates so far, the clock a picture's last use is told by.
  updates: u64,
}

impl<K> Default for GamePictures<K> {
  fn default() -> Self {
    Self::new(None)
  }
}

impl<K> GamePictures<K> {
  /// Updates a picture is kept for after the last build drawing it, about ten seconds of the overlay's builds.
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
  /// The URI `key`'s picture is shown at, `None` while it is made or where it cannot be; asks for it either way, so
  /// asking each build a picture is drawn keeps it.
  pub(crate) fn find_uri(&self, key: &K) -> Option<&str> {
    self.asked.borrow_mut().push(key.clone());

    match self.pictures.get(key) {
      Some(GamePicture::Shown { lease, .. }) => Some(lease.get_uri()),
      _ => None,
    }
  }

  /// Updates for a build: leases from `images` what was made since, asks those asked for and never seen, and lets go
  /// those unasked for long.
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
