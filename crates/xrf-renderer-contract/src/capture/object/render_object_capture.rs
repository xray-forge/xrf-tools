use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::capture::object::render_object_look::RenderObjectLook;

/// Pixels an object's picture spans on a side at most.
pub const RENDER_OBJECT_MOST_PIXELS: u32 = 4096;

/// Times over an object's picture is drawn at most.
pub const RENDER_OBJECT_MOST_SUPERSAMPLING: u32 = 8;

/// Times over an object's picture is drawn where nothing asks for another number: edges past this look the same.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_OBJECT_DEFAULT_SUPERSAMPLING: u32 = 4;

/// Frames an object's shading gathers over before its picture is kept, where nothing asks for another number.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_OBJECT_DEFAULT_SETTLE_FRAMES: u32 = 8;

/// Degrees an object's lens spans at most.
pub const RENDER_OBJECT_MOST_FIELD_OF_VIEW: f32 = 90.0;

/// A picture asked of a viewport of the one object its scene holds: cut out of its background, turned as asked, and
/// fitted to `width` by `height` pixels by what is seen of it rather than by its bounds.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderObjectCapture {
  /// A sphere holding all the object shows, in renderer space: how far the viewer stands follows its radius, so a
  /// loose one flattens the perspective and fits less finely.
  pub center: [f32; 3],
  pub radius: f32,
  /// Degrees the viewer stands around the vertical from the object's renderer `+z`, towards its `+x`.
  pub yaw: f32,
  /// Degrees the viewer stands above the object's middle.
  pub pitch: f32,
  /// Degrees the object is turned counter-clockwise on the picture.
  pub roll: f32,
  /// Degrees of the lens that just holds the sphere, setting the perspective whatever the picture is fitted to; zero
  /// for parallel rays.
  pub field_of_view: f32,
  /// Seconds into the object's texture animations it is taken at, which stand still there.
  pub time: f32,
  /// The picture's pixels across and down.
  pub width: u32,
  pub height: u32,
  /// The share of the picture kept empty along each edge, under a half.
  pub margin: f32,
  /// Times over on each side the picture is drawn before it is reduced to its pixels.
  pub supersampling: u32,
  /// Frames the picture is drawn before the one kept, for what builds over frames to settle.
  pub settle_frames: u32,
  pub look: RenderObjectLook,
}

impl RenderObjectCapture {
  /// Clamps its look to its schema bounds, as the renderer does on receipt, whether it is shown live or taken. A
  /// sphere, turn or size nothing can be drawn by is refused instead.
  pub fn hold_to_bounds(&mut self) {
    self.look.hold_to_bounds();
  }
}
