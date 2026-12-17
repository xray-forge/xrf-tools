use xrf_math::glam::Vec4;

/// What the flow-field foliage motion reads this frame, copied into the trees' `Wind` and the grass's `GrassWind`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FoliageWindValues {
  /// The way the wind blows across the engine's ground in `xy`, its speed in `z` and that speed's root in `w`, this
  /// frame and the last, which the motion measures the foliage's last place by.
  pub wind: Vec4,
  pub previous_wind: Vec4,
  /// The grass's turbulence, push and wave in `yzw`.
  pub grass: Vec4,
  /// The gusts, none while their strength in `x` is nothing: the metres apart they stand in `y`, and the cells their
  /// broad and smaller layers have moved downwind in `zw`, this frame and the last.
  pub gusts: Vec4,
  pub previous_gusts: Vec4,
  /// The trunks' swing speed and bend in `yz`, and one in `w` while the flow-field motion draws.
  pub trees: Vec4,
  /// How far the flow field has drifted in `xy`, in its units within its repeat, and the trunks' clock in `z`: the
  /// field the branches move through, then the grass's, each this frame and the last.
  pub trees_anim: Vec4,
  pub previous_trees_anim: Vec4,
  pub grass_anim: Vec4,
  pub previous_grass_anim: Vec4,
  /// The wetness in `z`, and one in `w` while the flora is lit as foliage.
  pub flora: Vec4,
}
