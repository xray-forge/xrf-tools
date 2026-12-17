use std::cell::RefCell;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;

use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_game_overlay::{OverlayImage, OverlayImageLease, OverlayImages};
use xrf_item::ItemIcon;
use xrf_vfs::XraySearch;

use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_pictures::GameItemPictures;

/// Item pictures as the overlay's screens show them, by URI: a screen asks for a picture's URI as it draws an item, and
/// one not yet decoded is asked of a worker thread and leased as it comes, shown from the next build. A picture no
/// screen drew for a while is let go, its texture freed. Sections sharing a picture share one lease. Kept by the
/// overlay and lent to the developer panels and the player's screens alike, so either decodes a picture once.
#[derive(Default)]
pub struct GameItemIcons {
  /// The catalog pictures are decoded for; another one starts over.
  catalog: Option<Arc<GameItemCatalog>>,
  /// The most pixels a cell of a picture spans, as they are decoded; another density starts over.
  density: u32,
  /// The worker decoding the catalog's tree's pictures; `None` without a catalog or a tree to read.
  loader: Option<GameItemIconLoader>,
  icons: HashMap<ItemIcon, GameItemIcon>,
  /// Pictures asked for since the last update, by screens holding the icons shared.
  asked: RefCell<Vec<ItemIcon>>,
  /// Updates so far, the clock a picture's last use is told by.
  updates: u64,
}

impl GameItemIcons {
  /// Updates a picture is kept for after the last build drawing it, about ten seconds of the overlay's builds.
  const KEEP: u64 = 300;

  /// The URI `picture` is shown at, `None` while it decodes or where it does not; asks for it either way, so asking
  /// each build a picture is drawn keeps it.
  pub fn find_uri(&self, picture: &ItemIcon) -> Option<&str> {
    self.asked.borrow_mut().push(picture.clone());

    match self.icons.get(picture) {
      Some(GameItemIcon::Shown { lease, .. }) => Some(lease.get_uri()),
      _ => None,
    }
  }

  /// Updates for a build with `catalog` and its tree's `search`, leasing from `images` pictures of at most `density`
  /// pixels a cell: starts over for another catalog or density, leases pictures decoded since, asks those asked for and
  /// never seen, and lets go those unasked for long.
  pub(crate) fn update(
    &mut self,
    catalog: Option<&Arc<GameItemCatalog>>,
    density: u32,
    search: impl FnOnce() -> Option<XraySearch>,
    images: &OverlayImages,
  ) {
    self.updates += 1;

    if self.density != density || self.catalog.as_ref().map(Arc::as_ptr) != catalog.map(Arc::as_ptr) {
      self.catalog = catalog.cloned();
      self.density = density;
      self.icons.clear();
      self.asked.get_mut().clear();
      self.loader = catalog
        .and_then(|catalog| Some(GameItemPictures::new(search()?, catalog.get_sheet(), density)))
        .and_then(GameItemIconLoader::start);
    }

    let Some(loader) = &self.loader else {
      self.asked.get_mut().clear();

      return;
    };

    for answer in loader.take() {
      let icon: GameItemIcon = match answer.image.map(|image| images.lease("item", &image)) {
        Ok(Some(lease)) => GameItemIcon::Shown {
          lease,
          used: self.updates,
        },
        Ok(None) => GameItemIcon::Failed,
        Err(error) => {
          log::warn!("An item shows no picture, as it does not decode: {error}");

          GameItemIcon::Failed
        }
      };

      self.icons.insert(answer.picture, icon);
    }

    for picture in self.asked.get_mut().drain(..) {
      match self.icons.get_mut(&picture) {
        Some(GameItemIcon::Shown { used, .. }) => *used = self.updates,
        Some(GameItemIcon::Decoding | GameItemIcon::Failed) => {}
        None => {
          if loader.ask(picture.clone()) {
            self.icons.insert(picture, GameItemIcon::Decoding);
          }
        }
      }
    }

    let updates: u64 = self.updates;

    self.icons.retain(|_, icon| match icon {
      GameItemIcon::Shown { used, .. } => updates - *used <= Self::KEEP,
      _ => true,
    });
  }
}

/// Where one picture stands.
enum GameItemIcon {
  /// Asked of the worker.
  Decoding,
  /// Leased, last asked for at update `used`.
  Shown { lease: OverlayImageLease, used: u64 },
  /// Never shown: its source does not decode. Not asked again until the catalog changes.
  Failed,
}

/// The worker thread decoding pictures in the order asked, ending as it is dropped.
struct GameItemIconLoader {
  asks: Sender<ItemIcon>,
  answers: Receiver<GameItemIconAnswer>,
}

/// A picture decoded, or why it was not.
struct GameItemIconAnswer {
  picture: ItemIcon,
  image: XrfResult<OverlayImage>,
}

impl GameItemIconLoader {
  /// Starts the worker over `pictures`; `None`, logged, when its thread does not start.
  fn start(mut pictures: GameItemPictures) -> Option<Self> {
    let (asks, asked): (Sender<ItemIcon>, Receiver<ItemIcon>) = mpsc::channel();
    let (answer, answers): (Sender<GameItemIconAnswer>, Receiver<GameItemIconAnswer>) = mpsc::channel();

    thread::Builder::new()
      .name(String::from("xrf-game-item-icons"))
      .spawn(move || {
        for picture in asked {
          let image: XrfResult<OverlayImage> = pictures.decode(&picture);

          if answer.send(GameItemIconAnswer { picture, image }).is_err() {
            return;
          }
        }
      })
      .inspect_err(|error| log::warn!("The item pictures' thread did not start, so items show none: {error}"))
      .ok()?;

    Some(Self { asks, answers })
  }

  /// Asks for `picture`; false once the worker stopped.
  fn ask(&self, picture: ItemIcon) -> bool {
    self.asks.send(picture).is_ok()
  }

  /// Takes the answers since the last take.
  fn take(&self) -> Vec<GameItemIconAnswer> {
    let mut answers: Vec<GameItemIconAnswer> = Vec::new();

    loop {
      match self.answers.try_recv() {
        Ok(answer) => answers.push(answer),
        Err(TryRecvError::Empty | TryRecvError::Disconnected) => return answers,
      }
    }
  }
}
