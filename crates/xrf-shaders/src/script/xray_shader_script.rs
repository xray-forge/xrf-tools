use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_lua::{XrayLuaMethodCall, XrayLuaScript};

use crate::script::{XrayShaderPass, XrayShaderSampler};

/// Renderer shader script and its passes with literal shader names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XrayShaderScript {
  passes: Vec<XrayShaderPass>,
  path: PathBuf,
}

impl XrayShaderScript {
  /// Parses a script and collects its `shader:begin` calls with literal arguments; a pass with a computed name is
  /// skipped.
  ///
  /// # Errors
  ///
  /// Returns an error when the script is not valid Lua.
  pub fn parse<P>(path: P, source: &str) -> XrfResult<Self>
  where
    P: AsRef<Path>,
  {
    let path: &Path = path.as_ref();
    let lua_script: XrayLuaScript = XrayLuaScript::parse(path, source)?;
    let begins: Vec<&XrayLuaMethodCall> = lua_script.method_calls("shader", "begin");
    let samplers: Vec<&XrayLuaMethodCall> = [XrayShaderSampler::SAMPLER_METHOD, XrayShaderSampler::TEXTURE_METHOD]
      .into_iter()
      .flat_map(|method| lua_script.method_calls("shader", method))
      .collect();
    let passes: Vec<XrayShaderPass> = begins
      .iter()
      .filter_map(|method_call| {
        let arguments: Vec<String> = method_call.literal_string_arguments()?;
        // `_pass(vs, ps)`, or `_passgs(vs, gs, ps)` on DX10 and later (`dx11ResourceManager_Scripting.cpp`).
        let (vertex_shader, pixel_shader) = match arguments.as_slice() {
          [vertex, pixel] | [vertex, _, pixel] => (vertex, pixel),
          _ => return None,
        };
        // A pass has the samplers bound after it and before its function's next `begin`.
        let from: usize = method_call.line_number();
        let to: usize = begins
          .iter()
          .filter(|next| next.function() == method_call.function() && next.line_number() > from)
          .map(|next| next.line_number())
          .min()
          .unwrap_or(usize::MAX);
        let mut bound: Vec<&XrayLuaMethodCall> = samplers
          .iter()
          .copied()
          .filter(|sampler| {
            sampler.function() == method_call.function() && sampler.line_number() >= from && sampler.line_number() < to
          })
          .collect();

        // In source order, across both kinds of call.
        bound.sort_by_key(|sampler| sampler.line_number());

        let bound: Vec<XrayShaderSampler> = bound.into_iter().filter_map(XrayShaderSampler::of).collect();

        Some(XrayShaderPass::of(method_call, vertex_shader.clone(), pixel_shader.clone()).with_samplers(bound))
      })
      .collect();

    Ok(Self {
      passes,
      path: path.to_path_buf(),
    })
  }

  pub fn passes(&self) -> &[XrayShaderPass] {
    &self.passes
  }

  /// Returns the first pass of `function`, such as [`XrayShaderPass::BASE_FUNCTION`].
  pub fn pass_of(&self, function: &str) -> Option<&XrayShaderPass> {
    self.passes.iter().find(|pass| pass.function() == Some(function))
  }

  pub fn path(&self) -> &Path {
    &self.path
  }
}

#[cfg(test)]
mod tests {
  use std::path::Path;

  use xrf_error::{XrfError, XrfResult};

  use crate::script::{
    XrayShaderBlendFactor, XrayShaderPass, XrayShaderPassState, XrayShaderSamplerTexture, XrayShaderScript,
  };

  #[test]
  fn collects_literal_shader_passes() -> XrfResult {
    let script: XrayShaderScript = XrayShaderScript::parse(
      Path::new("shaders/r3/example.s"),
      r#"
function normal(shader)
  shader:begin("vertex", "pixel"):sorting(1, false)
  shader:begin(dynamic_vertex, "dynamic_pixel")
  other:begin("ignored_vertex", "ignored_pixel")
  -- shader:begin("commented_vertex", "commented_pixel")
end
"#,
    )?;

    assert_eq!(script.path(), Path::new("shaders/r3/example.s"));
    assert_eq!(script.passes().len(), 1);
    assert_eq!(script.passes()[0].vertex_shader(), "vertex");
    assert_eq!(script.passes()[0].pixel_shader(), "pixel");

    Ok(())
  }

  #[test]
  fn reports_luajit_syntax_errors() {
    let result = XrayShaderScript::parse(Path::new("invalid.s"), "function normal(");

    assert!(matches!(result, Err(XrfError::Invalid { .. })));
  }
  // `shaders/r2/effects_lightplanes.s`: read by mistake, its commented-out first draft would give `zero, one`, which
  // draws nothing.
  #[test]
  fn reads_the_state_of_the_pass_the_engine_compiles() -> XrfResult {
    let script: XrayShaderScript = XrayShaderScript::parse(
      Path::new("shaders/r2/effects_lightplanes.s"),
      r#"
--[[
function normal		(shader, t_base, t_second, t_detail)
	shader:begin	("dumb","dumb")
			: blend		(true,blend.zero,blend.one)
end
]]

function normal		(shader, t_base, t_second, t_detail)
	shader:begin	("base_lplanes","base_lplanes")
			: fog		(false)
			: zb 		(true,false)
			: blend		(true,blend.srcalpha,blend.one)
			: aref 		(true,0)
			: sorting	(2, false)
	shader:sampler	("s_base")      :texture	(t_base)
end
"#,
    )?;

    let pass: &XrayShaderPass = script.pass_of(XrayShaderPass::BASE_FUNCTION).expect("a base pass");
    let state: &XrayShaderPassState = pass.state();

    assert_eq!(pass.vertex_shader(), "base_lplanes");
    assert!(state.is_blended);
    assert_eq!(state.blend_source, Some(XrayShaderBlendFactor::SourceAlpha));
    assert_eq!(state.blend_destination, Some(XrayShaderBlendFactor::One));
    assert!(state.is_alpha_tested);
    assert_eq!(state.alpha_reference, Some(0));
    assert!(state.is_depth_tested);
    assert!(!state.is_depth_written);
    assert!(!state.is_wallmark);

    Ok(())
  }

  // From `shaders/r2/effects_wallmarkblend.s`.
  #[test]
  fn reads_a_wall_mark_as_one() -> XrfResult {
    let script: XrayShaderScript = XrayShaderScript::parse(
      Path::new("shaders/r2/effects_wallmarkblend.s"),
      r#"
function normal		(shader, t_base, t_second, t_detail)
	shader:begin	("wmark",	"simple")
			: blend		(true,blend.srcalpha,blend.invsrcalpha)
			: aref 		(true,0)
			: zb 		(true,false)
			: wmark		(true)
end
"#,
    )?;

    let state: &XrayShaderPassState = script
      .pass_of(XrayShaderPass::BASE_FUNCTION)
      .expect("a base pass")
      .state();

    assert_eq!(state.blend_source, Some(XrayShaderBlendFactor::SourceAlpha));
    assert_eq!(state.blend_destination, Some(XrayShaderBlendFactor::InverseSourceAlpha));
    assert!(state.is_wallmark);

    Ok(())
  }

  // `shaders/r3/models_selflight.s`: its special pass draws the emitted light instead of distorting.
  #[test]
  fn reads_a_self_lit_pass_apart_from_a_distorting_one() -> XrfResult {
    let script: XrayShaderScript = XrayShaderScript::parse(
      Path::new("shaders/r3/models_selflight.s"),
      r#"
function normal		(shader, t_base, t_second, t_detail)
	shader:begin	("deffer_model_flat","deffer_base_flat")
			: fog		(false)
			: emissive 	(true)
end

function l_special	(shader, t_base, t_second, t_detail)
	shader:begin	("shadow_direct_model",	"accum_emissive")
			: zb 		(true,false)
			: fog		(false)
			: emissive 	(true)
end
"#,
    )?;

    let base: &XrayShaderPassState = script
      .pass_of(XrayShaderPass::BASE_FUNCTION)
      .expect("a base pass")
      .state();
    let special: &XrayShaderPassState = script
      .pass_of(XrayShaderPass::SPECIAL_FUNCTION)
      .expect("a special pass")
      .state();

    assert!(base.is_emissive && !base.is_distorting);
    assert!(special.is_emissive && !special.is_distorting);

    Ok(())
  }

  // `shaders/r2/effects_water.s`: textures are named once at the top, and each pass binds its own.
  #[test]
  fn reads_the_samplers_each_pass_binds() -> XrfResult {
    let script: XrayShaderScript = XrayShaderScript::parse(
      Path::new("shaders/r2/effects_water.s"),
      r#"
local tex_nmap                = "water\\water_normal"
local tex_dist                = "water\\water_dudv"
local tex_env0                = "$user$sky0"

function normal                (shader, t_base, t_second, t_detail)
  shader:begin                ("water_soft","water_soft")
        : blend                (true,blend.srcalpha,blend.invsrcalpha)
  shader:sampler        ("s_base")       :texture  (t_base)
  shader:sampler        ("s_nmap")       :texture  (tex_nmap)
  shader:sampler        ("s_env0")       :texture  (tex_env0)   : clamp()
  shader:sampler        ("s_leaves")     :texture  ("water\\water_foam") : wrap()
end

function l_special        (shader, t_base, t_second, t_detail)
  shader:begin                ("waterd_soft","waterd_soft")
  shader:sampler        ("s_distort")    :texture  (tex_dist)
end
"#,
    )?;

    let normal: &XrayShaderPass = script.pass_of(XrayShaderPass::BASE_FUNCTION).expect("a base pass");
    let special: &XrayShaderPass = script
      .pass_of(XrayShaderPass::SPECIAL_FUNCTION)
      .expect("a distortion pass");
    let texture = |pass: &XrayShaderPass, name: &str| pass.sampler(name).map(|sampler| sampler.texture().clone());

    assert_eq!(normal.samplers().len(), 4);
    assert_eq!(
      texture(normal, "s_base"),
      Some(XrayShaderSamplerTexture::Parameter {
        name: "t_base".to_owned(),
        index: 1,
      })
    );
    assert_eq!(
      texture(normal, "s_nmap"),
      Some(XrayShaderSamplerTexture::Named(r"water\water_normal".to_owned()))
    );
    assert_eq!(normal.sampler("s_env0").and_then(|it| it.texture().file()), None);
    assert_eq!(
      normal.sampler("s_leaves").and_then(|it| it.texture().file()),
      Some(r"water\water_foam")
    );
    assert_eq!(
      texture(special, "s_distort"),
      Some(XrayShaderSamplerTexture::Named(r"water\water_dudv".to_owned()))
    );
    assert!(special.sampler("s_nmap").is_none());

    Ok(())
  }

  // A parameter or local hides a top-level name of the same spelling, as in Lua.
  #[test]
  fn reads_a_samplers_texture_through_the_binding_nearest_it() -> XrfResult {
    let script: XrayShaderScript = XrayShaderScript::parse(
      Path::new("shaders/r2/effects_shadowed.s"),
      r#"
local t_base   = "outer\\base"
local tex_nmap = "outer\\normal"

function normal(shader, t_base, t_second, t_detail)
  local tex_nmap = "inner\\normal"

  shader:begin("model_def_lq", "model_def_lq")
  shader:sampler("s_base"):texture(t_base)
  shader:sampler("s_nmap"):texture(tex_nmap)
  shader:sampler("s_image"):texture(t_rt)
end
"#,
    )?;

    let normal: &XrayShaderPass = script.pass_of(XrayShaderPass::BASE_FUNCTION).expect("a base pass");
    let texture = |name: &str| normal.sampler(name).map(|sampler| sampler.texture().clone());

    assert_eq!(
      texture("s_base"),
      Some(XrayShaderSamplerTexture::Parameter {
        name: "t_base".to_owned(),
        index: 1,
      })
    );
    assert_eq!(
      texture("s_nmap"),
      Some(XrayShaderSamplerTexture::Named(r"inner\normal".to_owned()))
    );
    assert_eq!(
      texture("s_image"),
      Some(XrayShaderSamplerTexture::Global("t_rt".to_owned()))
    );

    Ok(())
  }

  // Shaped like `shaders/r3/effects_water.s`: `dx10texture` binds a texture, `dx10sampler` only a sampler state.
  #[test]
  fn reads_the_textures_a_dx10_pass_binds() -> XrfResult {
    let script: XrayShaderScript = XrayShaderScript::parse(
      Path::new("shaders/r3/effects_water.s"),
      r#"
local tex_nmap = "water\\water_normal"

function normal(shader, t_base, t_second, t_detail)
  shader:begin("water_soft", "water_soft")
        : blend(true, blend.srcalpha, blend.invsrcalpha)
  shader:dx10texture("s_base", t_base)
  shader:dx10texture("s_nmap", tex_nmap)
  shader:dx10texture("s_env0", "$user$sky0")
  shader:dx10sampler("smp_base")
end
"#,
    )?;

    let normal: &XrayShaderPass = script.pass_of(XrayShaderPass::BASE_FUNCTION).expect("a base pass");
    let texture = |name: &str| normal.sampler(name).map(|sampler| sampler.texture().clone());

    assert_eq!(
      normal.samplers().iter().map(|it| it.name()).collect::<Vec<&str>>(),
      ["s_base", "s_nmap", "s_env0"]
    );
    assert_eq!(
      texture("s_base"),
      Some(XrayShaderSamplerTexture::Parameter {
        name: "t_base".to_owned(),
        index: 1,
      })
    );
    assert_eq!(
      texture("s_nmap"),
      Some(XrayShaderSamplerTexture::Named(r"water\water_normal".to_owned()))
    );
    assert_eq!(normal.sampler("s_env0").and_then(|it| it.texture().file()), None);
    assert!(normal.state().is_blended);

    Ok(())
  }

  // A DX10 pass may name a geometry program too (`_passgs`); the pixel program is the last of the three.
  #[test]
  fn reads_a_pass_begun_with_a_geometry_program() -> XrfResult {
    let script: XrayShaderScript = XrayShaderScript::parse(
      Path::new("shaders/r3/geometry.s"),
      r#"function normal(shader) shader:begin("stub_default", "test", "stub_pixel") end"#,
    )?;

    let pass: &XrayShaderPass = script.pass_of(XrayShaderPass::BASE_FUNCTION).expect("a base pass");

    assert_eq!(
      (pass.vertex_shader(), pass.pixel_shader()),
      ("stub_default", "stub_pixel")
    );

    Ok(())
  }

  #[test]
  fn answers_nothing_for_a_function_the_script_does_not_declare() -> XrfResult {
    let script: XrayShaderScript = XrayShaderScript::parse(
      Path::new("shaders/r2/details_lod.s"),
      r#"
function l_special	(shader, t_base, t_second, t_detail)
	shader:begin	("lod","lod") : blend (false, blend.one, blend.zero) : zb (true, true)
end
"#,
    )?;

    assert!(script.pass_of(XrayShaderPass::BASE_FUNCTION).is_none());
    assert!(script.pass_of(XrayShaderPass::SPECIAL_FUNCTION).is_some());

    Ok(())
  }

  #[test]
  fn reads_a_bare_pass_as_the_state_a_pass_starts_in() -> XrfResult {
    let script: XrayShaderScript = XrayShaderScript::parse(
      Path::new("shaders/r2/bare.s"),
      "function normal(shader) shader:begin(\"v\", \"p\") end",
    )?;

    let state: &XrayShaderPassState = script.pass_of("normal").expect("a base pass").state();

    assert!(!state.is_blended);
    assert!(state.is_depth_tested);
    assert!(state.is_depth_written);

    Ok(())
  }
}
