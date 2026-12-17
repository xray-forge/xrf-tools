use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_overlay::OverlayImages;
use xrf_game_settings::GameItemPictureSource;
use xrf_icon_renderer::ModelFiles;
use xrf_item::{Item, ItemCategory, ItemIcon, ItemIconSource};

use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_drawings::GameItemDrawings;
use crate::catalog::game_item_icons_request::GameItemIconsRequest;
use crate::catalog::game_item_icons_source::GameItemIconsSource;
use crate::catalog::game_item_pictures::GameItemPictures;
use crate::catalog::game_picture_loader::GamePictureLoader;
use crate::catalog::game_pictures::GamePictures;
use crate::render::game_icon_drawer::GameIconDrawer;
use crate::render::game_view::GameView;

/// Item pictures as the overlay's screens show them, by URI: those the tree holds and, where the settings ask, those
/// drawn from models for items the tree gives only a place on the sheet. The sheet's shows until a model is drawn and
/// where it cannot be. Kept by the overlay and lent to the developer panels and the player's screens alike, so either
/// makes a picture once.
#[derive(Default)]
pub struct GameItemIcons {
  /// The catalog the pictures are of; another one starts over.
  catalog: Option<Arc<GameItemCatalog>>,
  /// How they were asked for; another way starts over.
  request: GameItemIconsRequest,
  /// Pictures the tree holds; sections sharing one share its lease.
  held: GamePictures<ItemIcon>,
  /// Pictures drawn from models, by section.
  drawn: GamePictures<String>,
}

impl GameItemIcons {
  /// The URI `item`'s picture is shown at, `None` while it is made or where it cannot be; asks for it either way, so
  /// asking each build a picture is drawn keeps it.
  pub fn find_uri(&self, item: &Item) -> Option<&str> {
    Self::is_drawn(item)
      .then(|| self.drawn.find_uri(&item.section))
      .flatten()
      .or_else(|| self.held.find_uri(&item.icon))
  }

  /// Whether `item`'s model shows it as well as its tree's picture does.
  pub(crate) fn is_drawn(item: &Item) -> bool {
    match item.icon.source {
      // A picture of the item's own was chosen for it, so it is never drawn over.
      ItemIconSource::File { .. } | ItemIconSource::Rendered { .. } => false,
      ItemIconSource::Sheet { .. } => {
        item.visual.is_some()
          && !matches!(
            item.category,
            // One box's model serves several rounds, told apart by the sheet's marks alone.
            ItemCategory::Ammo
            // An outfit's is the bundle it lies in the world as, not the suit worn.
            | ItemCategory::OutfitsLight
            | ItemCategory::OutfitsMedium
            | ItemCategory::OutfitsHeavy
          )
      }
    }
  }

  /// Updates for a build: starts over for another tree or `request`, then leases from `images` what was made since the
  /// last, models drawn by `view`'s renderer.
  pub(crate) fn update(
    &mut self,
    source: Option<GameItemIconsSource<'_>>,
    request: GameItemIconsRequest,
    view: &GameView,
    images: &OverlayImages,
  ) {
    let catalog: Option<&Arc<GameItemCatalog>> = source.map(|source| source.catalog);

    if self.request != request || self.catalog.as_ref().map(Arc::as_ptr) != catalog.map(Arc::as_ptr) {
      self.catalog = catalog.cloned();
      self.request = request;
      self.held = GamePictures::new(source.and_then(|source| Self::start_held(source, request)));
      self.drawn = GamePictures::new(
        source
          .filter(|_| request.source == GameItemPictureSource::Model)
          .and_then(|source| Self::start_drawn(source, request, view)),
      );
    }

    self.held.update(images);
    self.drawn.update(images);
  }

  /// Starts the worker decoding the pictures `source` holds.
  fn start_held(source: GameItemIconsSource<'_>, request: GameItemIconsRequest) -> Option<GamePictureLoader<ItemIcon>> {
    let mut pictures: GameItemPictures =
      GameItemPictures::new(source.files.search().ok()?, source.catalog.get_sheet(), request.density);

    GamePictureLoader::start("xrf-item-icons", move |icon| {
      pictures
        .decode(icon)
        .inspect_err(|error| log::warn!("An item shows no picture, as it does not decode: {error}"))
        .ok()
    })
  }

  /// Starts the worker drawing the models of `source`'s items.
  fn start_drawn(
    source: GameItemIconsSource<'_>,
    request: GameItemIconsRequest,
    view: &GameView,
  ) -> Option<GamePictureLoader<String>> {
    let files: XrfResult<ModelFiles> =
      ModelFiles::open(Arc::clone(source.files.get_host()), source.files.get_roots().clone());
    let drawings: GameItemDrawings = GameItemDrawings {
      catalog: Arc::clone(source.catalog),
      files: files
        .inspect_err(|error| log::warn!("Items show their tree's pictures, as its models cannot be read: {error}"))
        .ok()?,
      drawer: Arc::clone(view.get_icon_drawer()),
      density: request.density,
      drawing: GameIconDrawer::hash_drawing(source.shader_overrides, request.texture_lod),
    };

    GamePictureLoader::start("xrf-item-drawings", move |section: &String| {
      drawings
        .draw(section)
        .inspect_err(|error| log::info!("The item '{section}' shows its tree's picture, as it is not drawn: {error}"))
        .ok()
    })
  }
}
