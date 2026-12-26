use xrf_lua::XrayLuaMethodCall;

use crate::script::{XrayShaderPassState, XrayShaderSampler};

/// Pass begun by a `shader:begin` call with literal shader names, with its chained state and samplers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XrayShaderPass {
  /// Function that declares the pass, which decides when the engine compiles it.
  function: Option<String>,
  line_number: usize,
  pixel_shader: String,
  /// Samplers bound between this `begin` and the function's next one, in source order.
  samplers: Vec<XrayShaderSampler>,
  state: XrayShaderPassState,
  vertex_shader: String,
}

impl XrayShaderPass {
  /// Function of a surface's base element (`_lua_Create`).
  pub const BASE_FUNCTION: &'static str = "normal";

  /// Function that replaces [`Self::BASE_FUNCTION`] on DX10 and later when the script declares it and the base texture
  /// has a detail texture (`dx11ResourceManager_Scripting.cpp`, `_lua_Create`).
  pub const DETAILED_BASE_FUNCTION: &'static str = "normal_hq";

  /// Function of a surface's special element (`L_special`).
  ///
  /// It draws into the distortion target with `distort(true)` (`mapDistort`), or into the emissive light when the base
  /// pass has `emissive(true)` (`mapEmissive`).
  pub const SPECIAL_FUNCTION: &'static str = "l_special";

  /// Function of the deferred renderers' shadow element (`E[2]` in `_lua_Compile`); a script without it casts no
  /// shadow.
  pub const SHADOW_FUNCTION: &'static str = "l_point";

  /// Creates a pass from a `shader:begin` call and the calls chained onto it, without samplers.
  pub fn of(call: &XrayLuaMethodCall, vertex_shader: String, pixel_shader: String) -> Self {
    Self {
      function: call.function().map(str::to_owned),
      line_number: call.line_number(),
      pixel_shader,
      samplers: Vec::new(),
      state: XrayShaderPassState::of(call),
      vertex_shader,
    }
  }

  /// Returns the pass with these samplers.
  pub(crate) fn with_samplers(mut self, samplers: Vec<XrayShaderSampler>) -> Self {
    self.samplers = samplers;

    self
  }

  pub fn function(&self) -> Option<&str> {
    self.function.as_deref()
  }

  pub fn line_number(&self) -> usize {
    self.line_number
  }

  pub fn pixel_shader(&self) -> &str {
    &self.pixel_shader
  }

  pub fn samplers(&self) -> &[XrayShaderSampler] {
    &self.samplers
  }

  /// Finds a sampler by its name in the shader, such as `s_nmap`.
  pub fn sampler(&self, name: &str) -> Option<&XrayShaderSampler> {
    self.samplers.iter().find(|sampler| sampler.name() == name)
  }

  pub fn state(&self) -> &XrayShaderPassState {
    &self.state
  }

  pub fn vertex_shader(&self) -> &str {
    &self.vertex_shader
  }
}
