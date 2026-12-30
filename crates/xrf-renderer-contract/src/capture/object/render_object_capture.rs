use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::capture::object::render_object_look::RenderObjectLook;
use crate::view::render_texture_filtering::RenderTextureFiltering;

/// Largest width or height of an object picture, in pixels.
pub const RENDER_OBJECT_MOST_PIXELS: u32 = 4096;

/// Highest supersampling factor of an object picture, on each side.
pub const RENDER_OBJECT_MOST_SUPERSAMPLING: u32 = 8;

/// Default supersampling factor of an object picture; higher factors do not visibly improve edges.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_OBJECT_DEFAULT_SUPERSAMPLING: u32 = 4;

/// Default number of frames an object's shading accumulates before its picture is kept.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_OBJECT_DEFAULT_SETTLE_FRAMES: u32 = 8;

/// Default texture filtering of an object picture, the sharpest one, as the picture is drawn once.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING: RenderTextureFiltering = RenderTextureFiltering::Anisotropic16;

/// Widest field of view of an object picture, in degrees.
pub const RENDER_OBJECT_MOST_FIELD_OF_VIEW: f32 = 90.0;

/// Request for a picture of the one object in a viewport's scene, cut out of its background.
///
/// The object is turned as asked and fitted to `width` by `height` pixels by its visible extent, not by its bounds.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderObjectCapture {
  /// Centre of a sphere that holds everything the object shows, in renderer space.
  ///
  /// The viewer's distance follows `radius`, so a loose sphere flattens the perspective and fits less finely.
  pub center: [f32; 3],
  pub radius: f32,
  /// Degrees the viewer is turned around the vertical, from the object's renderer `+z` towards its `+x`.
  pub yaw: f32,
  /// Degrees the viewer is raised above the object's middle.
  pub pitch: f32,
  /// Degrees the object is turned counter-clockwise in the picture.
  pub roll: f32,
  /// Field of view that just holds the sphere, in degrees; zero gives an orthographic view.
  ///
  /// It sets the perspective only, whatever the picture is then fitted to.
  pub field_of_view: f32,
  /// Time at which the object's texture animations are held, in seconds.
  pub time: f32,
  /// Picture size in pixels.
  pub width: u32,
  pub height: u32,
  /// Share of the picture kept empty along each edge, under 0.5.
  pub margin: f32,
  /// Supersampling factor on each side, reduced to the picture's pixels afterwards.
  pub supersampling: u32,
  /// Frames drawn before the one that is kept, so effects that accumulate over frames settle.
  pub settle_frames: u32,
  /// Texture filtering of the picture, independent of the viewports' own.
  ///
  /// The scene sets which mips load (`RenderAssetSource::get_texture_quality`).
  pub texture_filtering: RenderTextureFiltering,
  pub look: RenderObjectLook,
}

impl RenderObjectCapture {
  /// Clamps the look to its schema bounds, as the renderer does on receipt.
  ///
  /// A sphere, turn or size that cannot be drawn is not clamped; the renderer refuses it.
  pub fn hold_to_bounds(&mut self) {
    self.look.hold_to_bounds();
  }
}
