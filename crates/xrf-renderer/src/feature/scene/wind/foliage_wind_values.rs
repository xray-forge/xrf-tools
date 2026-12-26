use xrf_math::glam::Vec4;

/// Flow-field foliage motion of this frame, copied into the trees' `Wind` and the grass's `GrassWind`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FoliageWindValues {
  /// Wind's direction across the engine's ground in `xy`, its speed in `z` and the speed's square root in `w`, in this
  /// frame and the last, for the foliage's motion.
  pub wind: Vec4,
  pub previous_wind: Vec4,
  /// Turbulence, push and wave of the grass in `yzw`.
  pub grass: Vec4,
  /// Gusts, off while their strength in `x` is 0: their spacing in metres in `y`, and the cells their broad and smaller
  /// layers have moved downwind in `zw`, in this frame and the last.
  pub gusts: Vec4,
  pub previous_gusts: Vec4,
  /// Trunks' swing speed and bend in `yz`; `w` is 1 while the flow-field motion draws.
  pub trees: Vec4,
  /// Drift of the flow field in `xy`, in its units within its repeat, and the trunks' clock in `z`: the branches'
  /// field, then the grass's, each in this frame and the last.
  pub trees_anim: Vec4,
  pub previous_trees_anim: Vec4,
  pub grass_anim: Vec4,
  pub previous_grass_anim: Vec4,
  /// Wetness in `z`; `w` is 1 while the flora is lit as foliage.
  pub flora: Vec4,
}
