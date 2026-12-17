use std::borrow::Cow;

use xrf_renderer_contract::{CameraView, RenderLighting, RenderViewOptions};

use crate::capture::map::map_capture_look::MapCaptureLook;
use crate::capture::map::map_tile::MapTile;
use crate::capture::object::object_capture_look::ObjectCaptureLook;
use crate::capture::object::object_shot::ObjectShot;

/// One view a capture draws beside its viewport's own: a level map's tile or an object's picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CaptureShot {
  Tile(MapTile),
  Object(ObjectShot),
}

impl CaptureShot {
  /// The pixels it is drawn at, across and down.
  pub fn get_drawn_size(&self) -> (u32, u32) {
    match self {
      Self::Tile(tile) => tile.get_drawn_size(),
      Self::Object(object) => object.get_drawn_size(),
    }
  }

  /// Its view, renderer space, unjittered.
  pub fn get_view(&self) -> CameraView {
    match self {
      Self::Tile(tile) => tile.get_view(),
      Self::Object(object) => object.get_view(),
    }
  }

  /// The options it is drawn with, from the viewport's `options`; an object's are its own.
  pub fn apply_look(&self, options: &RenderViewOptions) -> RenderViewOptions {
    match self {
      Self::Tile(tile) => MapCaptureLook::apply(options, tile),
      Self::Object(object) => ObjectCaptureLook::create(&object.capture),
    }
  }

  /// The same, metering: its exposure adapts as its kind meters.
  pub fn apply_metering_look(&self, options: &RenderViewOptions) -> RenderViewOptions {
    match self {
      Self::Tile(tile) => MapCaptureLook::apply_metering(options, tile),
      Self::Object(object) => ObjectCaptureLook::create(&object.capture),
    }
  }

  /// The lighting it is drawn under, from the viewport's; an object's is its own.
  pub fn apply_lighting<'a>(&self, lighting: Cow<'a, RenderLighting>) -> Cow<'a, RenderLighting> {
    match self {
      Self::Tile(_) => Cow::Owned(MapCaptureLook::apply_lighting(&lighting)),
      Self::Object(object) => Cow::Owned(ObjectCaptureLook::create_lighting(&object.capture)),
    }
  }
}
