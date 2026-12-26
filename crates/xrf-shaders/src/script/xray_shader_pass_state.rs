use xrf_lua::{XrayLuaChainedCall, XrayLuaMethodCall, XrayLuaValue};

use crate::script::XrayShaderBlendFactor;

/// Render state of one pass, set by the calls chained onto its `shader:begin`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct XrayShaderPassState {
  /// Whether the pass blends over the target, `blend(true, ...)`.
  pub is_blended: bool,
  pub blend_source: Option<XrayShaderBlendFactor>,
  pub blend_destination: Option<XrayShaderBlendFactor>,
  /// Whether the pass discards texels below `alpha_reference`, `aref(true, n)`.
  pub is_alpha_tested: bool,
  pub alpha_reference: Option<u8>,
  /// Whether the pass tests depth, the first argument of `zb`.
  pub is_depth_tested: bool,
  /// Whether the pass writes depth, the second argument of `zb`.
  pub is_depth_written: bool,
  /// Whether the pass draws a wall mark, `wmark(true)`, which has its own depth bias.
  pub is_wallmark: bool,
  /// Whether the pass draws into the distortion target, `distort(true)`.
  pub is_distorting: bool,
  /// Whether the surface is self-lit, `emissive(true)`, so its special pass draws the light it emits.
  pub is_emissive: bool,
}

impl XrayShaderPassState {
  /// State of a pass with nothing chained: depth is tested and written, nothing else is on.
  const DEFAULT: Self = Self {
    alpha_reference: None,
    blend_destination: None,
    blend_source: None,
    is_alpha_tested: false,
    is_blended: false,
    is_depth_tested: true,
    is_depth_written: true,
    is_wallmark: false,
    is_distorting: false,
    is_emissive: false,
  };

  /// Reads the state from the calls chained onto a `shader:begin`.
  pub fn of(call: &XrayLuaMethodCall) -> Self {
    let mut state: Self = Self::DEFAULT;

    for chained in call.chained() {
      match chained.method() {
        "blend" => state.read_blend(chained),
        "aref" => state.read_alpha_reference(chained),
        "zb" => state.read_depth(chained),
        "wmark" => state.is_wallmark = Self::is_switched_on(chained),
        "distort" => state.is_distorting = Self::is_switched_on(chained),
        "emissive" => state.is_emissive = Self::is_switched_on(chained),
        _ => {}
      }
    }

    state
  }

  /// Returns whether the call's first argument is the literal `true`.
  fn is_switched_on(chained: &XrayLuaChainedCall) -> bool {
    chained.argument(0).is_some_and(XrayLuaValue::is_true)
  }

  fn read_blend(&mut self, chained: &XrayLuaChainedCall) {
    self.is_blended = Self::is_switched_on(chained);
    self.blend_source = Self::factor(chained.argument(1));
    self.blend_destination = Self::factor(chained.argument(2));
  }

  fn read_alpha_reference(&mut self, chained: &XrayLuaChainedCall) {
    self.is_alpha_tested = Self::is_switched_on(chained);
    self.alpha_reference = chained
      .argument(1)
      .and_then(XrayLuaValue::as_number)
      .map(|reference| reference.clamp(0.0, f64::from(u8::MAX)) as u8);
  }

  fn read_depth(&mut self, chained: &XrayLuaChainedCall) {
    self.is_depth_tested = Self::is_switched_on(chained);
    self.is_depth_written = chained.argument(1).is_some_and(XrayLuaValue::is_true);
  }

  fn factor(value: Option<&XrayLuaValue>) -> Option<XrayShaderBlendFactor> {
    value
      .and_then(XrayLuaValue::as_name)
      .and_then(XrayShaderBlendFactor::of)
  }
}
