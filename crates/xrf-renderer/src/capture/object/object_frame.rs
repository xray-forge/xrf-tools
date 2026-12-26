use xrf_math::glam::{UVec2, Vec2};

/// Rectangle of an object's framing view that its picture is cut to, in normalized device coordinates with `y` up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ObjectFrame {
  pub center: Vec2,
  pub size: Vec2,
}

impl ObjectFrame {
  /// Rectangle covering the whole view.
  pub(crate) const WHOLE: Self = Self {
    center: Vec2::ZERO,
    size: Vec2::splat(2.0),
  };

  /// Returns the smallest rectangle of `picture`'s proportions that contains the whole view.
  pub(crate) fn around(picture: UVec2) -> Self {
    let picture: Vec2 = picture.max(UVec2::ONE).as_vec2();

    Self {
      center: Vec2::ZERO,
      size: picture * (2.0 / picture.min_element()),
    }
  }

  /// Returns the smallest rectangle of `picture`'s proportions around the visible object, keeping `margin` of each side
  /// empty.
  ///
  /// `least` is the first visible pixel and `most` is one past the last, from the top left of a view `drawn` pixels a
  /// side.
  pub(crate) fn fit(least: UVec2, most: UVec2, drawn: u32, picture: UVec2, margin: f32) -> Self {
    let pixel: f32 = 2.0 / drawn as f32;
    let (least, most): (Vec2, Vec2) = (least.as_vec2() * pixel, most.as_vec2() * pixel);
    let middle: Vec2 = (least + most) * 0.5;
    let picture: Vec2 = picture.as_vec2();
    // View units per picture pixel at which the object just fits the tighter side.
    let scale: f32 = ((most - least) / (picture * (1.0 - margin * 2.0))).max_element();

    Self {
      center: Vec2::new(middle.x - 1.0, 1.0 - middle.y),
      size: picture * scale,
    }
  }
}
