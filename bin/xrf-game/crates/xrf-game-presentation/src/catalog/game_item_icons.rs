use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_overlay::OverlayImages;
use xrf_game_settings::GameItemPictureSource;
use xrf_icon_renderer::ModelFiles;
use xrf_item::{ItemIcon, ItemIconSource};
use xrf_sprite::ItemIconPictures;

use crate::catalog::game_catalog_item::GameCatalogItem;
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
/// where it cannot be; an item with no place there is always drawn. Kept by the overlay and lent to the developer
/// panels and the player's screens alike, so either makes a picture once.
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
  /// The URI the picture of `listed` is shown at, `None` while it is made or where it cannot be; asks for it either
  /// way, so asking each build a picture is drawn keeps it.
  pub fn find_uri(&self, listed: &GameCatalogItem) -> Option<&str> {
    Self::is_drawn(listed, self.request.source)
      .then(|| self.drawn.find_uri(&listed.item.section))
      .flatten()
      .or_else(|| self.held.find_uri(&listed.item.icon))
  }

  /// Whether the picture of `listed` is drawn from a model where its tree's come from `source`.
  pub(crate) fn is_drawn(listed: &GameCatalogItem, source: GameItemPictureSource) -> bool {
    match listed.item.icon.source {
      // A picture of the item's own was chosen for it, so it is never drawn over.
      ItemIconSource::File { .. } | ItemIconSource::Rendered { .. } => false,
      ItemIconSource::Sheet { .. } => {
        source == GameItemPictureSource::Model
          && listed
            .render
            .as_ref()
            .is_some_and(|render| render.visual.is_some() || listed.item.visual.is_some())
      }
      // Nothing else of it shows.
      ItemIconSource::Model => true,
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
      self.drawn = GamePictures::new(source.and_then(|source| Self::start_drawn(source, request, view)));
    }

    self.held.update(images);
    self.drawn.update(images);
  }

  /// Starts the worker decoding the pictures `source` holds.
  fn start_held(source: GameItemIconsSource<'_>, request: GameItemIconsRequest) -> Option<GamePictureLoader<ItemIcon>> {
    let mut pictures: GameItemPictures = GameItemPictures {
      pictures: ItemIconPictures::new(source.files.search().ok()?, source.catalog.get_sheet()),
      density: request.density,
    };

    GamePictureLoader::start("xrf-item-icons", move |icon| {
      pictures
        .decode(icon)
        .inspect_err(|error| log::warn!("An item shows no picture, as it does not decode: {error}"))
        .ok()
    })
  }

  /// Starts the worker drawing the models of `source`'s items; none where no item's picture is drawn.
  fn start_drawn(
    source: GameItemIconsSource<'_>,
    request: GameItemIconsRequest,
    view: &GameView,
  ) -> Option<GamePictureLoader<String>> {
    if !source
      .catalog
      .get_items()
      .iter()
      .any(|listed| Self::is_drawn(listed, request.source))
    {
      return None;
    }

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
