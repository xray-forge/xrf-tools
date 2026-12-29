use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_objects::EntityName;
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

/// Item pictures of the overlay's screens, by URI: the tree's own and those drawn from models.
///
/// An item on the tree's sheet is drawn from its model only when the settings request it, and shows its sheet picture
/// until then or when drawing fails. An item without any picture in the tree is always drawn. The developer panels and
/// the player's screens share it, so a picture is made once.
#[derive(Default)]
pub struct GameItemIcons {
  /// Catalog of the pictures; a change starts them over.
  catalog: Option<Arc<GameItemCatalog>>,
  /// Requested look of the pictures; a change starts them over.
  request: GameItemIconsRequest,
  /// Pictures from the tree; items sharing one share its lease.
  held: GamePictures<ItemIcon>,
  /// Pictures drawn from models, by entity.
  drawn: GamePictures<EntityName>,
}

impl GameItemIcons {
  /// Returns the URI of `listed`'s picture, or `None` while it is being made or when it cannot be made.
  ///
  /// The call also requests the picture and keeps it alive, so call it in every build that draws it.
  pub fn find_uri(&self, listed: &GameCatalogItem) -> Option<&str> {
    Self::is_drawn(listed, self.request.source)
      .then(|| self.drawn.find_uri(&listed.entity))
      .flatten()
      .or_else(|| self.held.find_uri(&listed.item.icon))
  }

  /// Returns whether the picture of `listed` is drawn from a model under the setting `source`.
  pub(crate) fn is_drawn(listed: &GameCatalogItem, source: GameItemPictureSource) -> bool {
    match listed.item.icon.source {
      // A picture made for the item itself is never replaced.
      ItemIconSource::File { .. } | ItemIconSource::Rendered { .. } => false,
      ItemIconSource::Sheet { .. } => {
        source == GameItemPictureSource::Model
          && listed
            .render
            .as_ref()
            .is_some_and(|render| render.visual.is_some() || listed.item.visual.is_some())
      }
      // The item has no other picture.
      ItemIconSource::Model => true,
    }
  }

  /// Updates the pictures for a build, leasing from `images` those made since the last one.
  ///
  /// A new tree or `request` starts them over. Models are drawn by `view`'s renderer.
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

  /// Starts the worker that decodes the tree's own pictures.
  fn start_held(source: GameItemIconsSource<'_>, request: GameItemIconsRequest) -> Option<GamePictureLoader<ItemIcon>> {
    let mut pictures: GameItemPictures = GameItemPictures {
      pictures: ItemIconPictures::new(source.files.search().ok()?, source.catalog.get_sheet()),
      density: request.quality.density,
    };

    GamePictureLoader::start("xrf-item-icons", move |icon| {
      pictures
        .decode(icon)
        .inspect_err(|error| log::warn!("An item shows no picture, as it does not decode: {error}"))
        .ok()
    })
  }

  /// Starts the worker that draws models, or returns `None` when no item's picture is drawn from one.
  fn start_drawn(
    source: GameItemIconsSource<'_>,
    request: GameItemIconsRequest,
    view: &GameView,
  ) -> Option<GamePictureLoader<EntityName>> {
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
      quality: request.quality,
      shaders: GameIconDrawer::hash_shaders(source.shader_overrides),
    };

    GamePictureLoader::start("xrf-item-drawings", move |entity: &EntityName| {
      drawings
        .draw(entity)
        .inspect_err(|error| log::info!("The item '{entity}' shows its tree's picture, as it is not drawn: {error}"))
        .ok()
    })
  }
}
