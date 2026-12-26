use serde::{Deserialize, Serialize};

use crate::capture::object::render_object_capture::RenderObjectCapture;
use crate::view::asset::render_asset_lighting::RenderAssetLighting;
use crate::viewport::page::render_backdrop_checkerboard::RenderBackdropCheckerboard;

/// Staging of an asset viewer: its light, its backdrop, and the texturing of its surfaces.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[derive(Default)]
pub struct RenderAssetPreview {
  /// Light used in place of the weather's, or `None` for a level.
  pub lighting: Option<RenderAssetLighting>,
  /// Backdrop colour where nothing is drawn and neither sky nor fog shows, each channel from 0 to 1.
  ///
  /// `None` uses the level viewer's own.
  pub backdrop: Option<[f32; 3]>,
  /// Checkerboard of the backdrop and a second colour, or `None` for a plain backdrop.
  pub backdrop_checkerboard: Option<RenderBackdropCheckerboard>,
  /// Repeats of a UV checker over a surface's base coordinate, drawn in place of its textures; 0 for none.
  pub checker: f32,
  /// Colour of surfaces that name no base texture, each channel from 0 to 1, or `None` for white.
  pub plain_color: Option<[f32; 3]>,
  /// Live preview of the scene's one object as its capture draws it, or `None` for the viewport's own view.
  ///
  /// The capture's viewer, lights and look replace the camera and every option except the backdrop, and the whole
  /// sphere stays in view.
  pub object: Option<RenderObjectCapture>,
}
