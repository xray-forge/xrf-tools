use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{RenderDisplayTransform, RenderGradingSettings, RenderViewOptions};

use crate::feature::image::exposure::adaptation::exposure_metering::ExposureMetering;
use crate::feature::image::present::display::display_curves::{
  agx, get_graded, get_key_match, get_least_shown, pbr_neutral,
};

/// Display of a viewport's scene by the present pass, numbered as in `common/display_transform.wgsl`.
///
/// The scene is shown as it is when its passes tonemapped it, by the extended Reinhard curve for linear light at
/// display-encoded values, or by a display transform for physical light.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum DisplayMode {
  AsIs = 0,
  Tonemapped = 1,
  ExtendedReinhard = 2,
  Agx = 3,
  PbrNeutral = 4,
}

impl DisplayMode {
  /// Colour of the land that transforms are anchored on, a warm earth, because AgX's response depends on hue.
  pub(crate) const ANCHOR_HUE: Vec3 = Vec3::new(1.0, 0.75, 0.45);
  /// Range of keys an anchor is solved in.
  ///
  /// The lower end is the least the extended Reinhard curve shows above the display's first level, `(1/255)^2.2`, or
  /// the least the transform shows (`get_least_shown`) if higher; lifting darker keys would push moonlit areas into the
  /// transform's shoulder. The upper end is display white, which AgX and PBR Neutral reach only at their bounds.
  const ANCHOR_KEYS: (f32, f32) = (5.07e-6, 1.0);
  /// Largest lowering and lift of a transform's anchor, in stops.
  const ANCHOR_BOUNDS: (f32, f32) = (-6.0, 8.0);
  /// Stops below the transform's least shown luminance over which the lift changes from the key's anchor to the bright
  /// end's.
  const BRIGHT_FADE_STOPS: f32 = 2.0;

  /// Returns the display mode for a view's options.
  pub fn of(options: &RenderViewOptions) -> Self {
    if !options.is_scene_linear() {
      return Self::AsIs;
    }

    if !options.is_light_linear() {
      return Self::Tonemapped;
    }

    match options.features.display_transform {
      RenderDisplayTransform::ExtendedReinhard => Self::ExtendedReinhard,
      RenderDisplayTransform::Agx => Self::Agx,
      RenderDisplayTransform::PbrNeutral => Self::PbrNeutral,
    }
  }

  /// Returns the mode's number in the shaders.
  pub(crate) fn get_index(self) -> u32 {
    self as u32
  }

  /// Returns the display vector for `shown_for_display` in `common/display_transform` and its inverse: the mode's
  /// number, `grading`'s contrast and saturation, and the lift for `metering` (`get_lift`).
  ///
  /// The present and lighting passes use the same one, so a picture placed in the scene through the inverse is shown
  /// unchanged.
  pub fn get_display(self, grading: &RenderGradingSettings, metering: &ExposureMetering) -> Vec4 {
    Vec4::new(
      self.get_index() as f32,
      grading.contrast,
      grading.saturation,
      self.get_lift(metering.key, metering.bright, grading.contrast),
    )
  }

  /// Returns the stops by which a transform's anchor lifts linear lighting after grading, or zero for a mode without a
  /// transform.
  ///
  /// The anchor shows the land's colour (`ANCHOR_HUE`) at the exposed `key` (`ExposureState::key`), graded by
  /// `contrast`, as bright as the extended Reinhard curve does; the transform keeps its own contrast around it.
  #[cfg(test)]
  pub(crate) fn get_anchor_stops(self, key: f32, contrast: f32) -> f32 {
    self.get_bounded(key, None, contrast)
  }

  /// Returns the stops by which the frame is lifted: the anchor at its exposed `key`, limited in dark frames so that
  /// its exposed `bright` end is not shown brighter than by the extended Reinhard curve.
  ///
  /// The limit applies only when the key is below the least the transform shows, such as at night under AgX, where the
  /// lift would push moonlit areas into the shoulder. Above that the key alone decides, since a dusk's bright end is
  /// its fires and glints, which would darken the land.
  pub(crate) fn get_lift(self, key: f32, bright: Option<f32>, contrast: f32) -> f32 {
    self.get_bounded(key, bright, contrast)
  }

  /// Returns the transform that linear lighting is shown through, or `None` for the extended Reinhard curve and a
  /// tonemapped scene.
  fn get_transform(self) -> Option<fn(Vec3) -> Vec3> {
    match self {
      Self::Agx => Some(agx),
      Self::PbrNeutral => Some(pbr_neutral),
      Self::AsIs | Self::Tonemapped | Self::ExtendedReinhard => None,
    }
  }

  /// Returns the match at `key`, limited by the match at `bright` as the graded key falls below the least the transform
  /// shows, fully so `BRIGHT_FADE_STOPS` below it.
  fn get_bounded(self, key: f32, bright: Option<f32>, contrast: f32) -> f32 {
    let Some(transform) = self.get_transform() else {
      return 0.0;
    };
    let least: f32 = get_least_shown(transform, Self::ANCHOR_HUE);
    let lift: f32 = Self::get_match(transform, least, key, contrast);
    let Some(bright) = bright else {
      return lift;
    };
    let under: f32 = (least / get_graded(key, contrast).max(f32::MIN_POSITIVE)).log2();
    let bounded: f32 = lift.min(Self::get_match(transform, least, bright, contrast));

    lift + (bounded - lift) * (under / Self::BRIGHT_FADE_STOPS).clamp(0.0, 1.0)
  }

  /// Returns the stops that make `transform` show the land's colour (`ANCHOR_HUE`) at the exposed `key`, graded by
  /// `contrast`, as the extended Reinhard curve does, with the key held within `ANCHOR_KEYS` and above `least`.
  fn get_match(transform: fn(Vec3) -> Vec3, least: f32, key: f32, contrast: f32) -> f32 {
    let (lowest, most): (f32, f32) = Self::ANCHOR_KEYS;
    let shown: f32 = get_graded(key, contrast).clamp(lowest.max(least), most);

    get_key_match(transform, (shown, Self::ANCHOR_HUE), Self::ANCHOR_BOUNDS)
  }
}
