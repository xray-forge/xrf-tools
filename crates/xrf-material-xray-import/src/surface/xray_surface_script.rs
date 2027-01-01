use std::sync::Arc;

use xray_shaders::{
  XrayShaderBlendFactor, XrayShaderPass, XrayShaderPassState, XrayShaderSampler, XrayShaderSamplerTexture,
  XrayShaderScript,
};
use xrf_extension::XrayExtension;
use xrf_vfs::{XrayAsset, XraySearch};

use crate::descriptor::XrayMaterialDescriptor;
use crate::surface::{
  XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDraw, XraySurfaceEmission, XraySurfaceFade,
  XraySurfaceSampler, XraySurfaceScriptFile,
};
use crate::texture::XrayTextureScope;
use crate::xray_material_resolver::XrayMaterialResolver;

/// Reads the renderer script of a shader name, which the engine prefers over the blender library.
pub(crate) struct XraySurfaceScript;

impl XraySurfaceScript {
  /// Script directory of the DX10 and DX11 renderers, `r3\` of `getShaderPath()` under `$game_shaders$`
  /// (`xrRender_R2/r2.h`); the vanilla engine runs DX11 by default.
  pub(crate) const SHADER_SCRIPT_DIRECTORY: &'static str = "shaders\\r3";

  /// Positions of `t_base` and `t_second` among a script function's parameters; the compiler is the first.
  const FIRST_TEXTURE_PARAMETER: usize = 1;
  const SECOND_TEXTURE_PARAMETER: usize = 2;

  /// Directory separator in a shader name.
  const NAME_DELIMITER: char = '\\';

  /// Character that replaces it in a script's name: `effects\lightplanes` becomes `effects_lightplanes`.
  const NAMESPACE_DELIMITER: char = '_';

  /// Water program of the engine (`shaders/r3/water.vs`), and the prefix of its variants: `water_soft` in the vanilla
  /// engine; `water_regular`, `water_studen`, `water_ryaska` and `water_underground` in the extended engine.
  const WATER_PROGRAM: &'static str = "water";
  const WATER_VARIANT_PREFIX: &'static str = "water_";

  /// Pixel program of a dim self-lit surface; any other program in a self-lit script makes a bright one.
  const DIM_EMISSION_PROGRAM: &'static str = "accum_emissivel";

  /// Vertex programs that colour a model by its fade: at the rim, and facing the eye.
  const RIM_FADE_PROGRAM: &'static str = "model_distort";
  const FACING_FADE_PROGRAM: &'static str = "model_distort_inv";

  /// Unlit pixel programs that multiply the texel by the vertex colour.
  const TEXEL_FADE_PROGRAMS: [&'static str; 2] = ["particle", "particle_hard"];

  /// Pixel program that writes the product of the vertex's and the texel's alpha into every channel.
  const ALPHA_ONLY_FADE_PROGRAM: &'static str = "particle_alphaonly";

  /// Returns the logical path of a shader's script, with the `.s` extension that `LS_Load` filters by.
  pub(crate) fn resolve_logical_path(shader_name: &str) -> String {
    format!(
      "{}\\{}.{}",
      Self::SHADER_SCRIPT_DIRECTORY,
      shader_name.replace(Self::NAME_DELIMITER, &Self::NAMESPACE_DELIMITER.to_string()),
      XrayExtension::S
    )
  }

  /// Loads the script of a shader name, or returns `None` when there is none or it cannot be parsed.
  pub(crate) fn load(search: &XraySearch, shader_name: &str) -> Option<XraySurfaceScriptFile> {
    let logical_path: String = Self::resolve_logical_path(shader_name);
    let asset: XrayAsset = search.find(&logical_path).ok()??;
    let script: Arc<XrayShaderScript> = search
      .read_parsed(&asset, |bytes| {
        XrayShaderScript::parse(&logical_path, &String::from_utf8_lossy(&bytes))
      })
      .ok()?;

    Some(XraySurfaceScriptFile {
      asset,
      logical_path,
      script,
    })
  }

  /// Describes the surface that a script draws with these textures, or returns `None` for a script without a base or
  /// special pass.
  pub(crate) fn describe(
    search: &XraySearch,
    scope: &XrayTextureScope,
    file: &XraySurfaceScriptFile,
    textures: &[String],
  ) -> Option<XraySurfaceDescriptor> {
    let script: &XrayShaderScript = &file.script;
    let base: Option<&XrayShaderPass> = Self::find_base_pass(script, search, scope, textures);
    let special: Option<&XrayShaderPass> = script.pass_of(XrayShaderPass::SPECIAL_FUNCTION);
    // Either pass makes a script the shader (`_lua_HasShader`); with only a special pass, nothing is drawn into the
    // scene.
    let pass: &XrayShaderPass = base.or(special)?;
    let state: &XrayShaderPassState = pass.state();
    let samplers: Vec<XraySurfaceSampler> = base
      .into_iter()
      .chain(special)
      .flat_map(|pass| Self::list_samplers(pass, textures))
      .collect();

    Some(XraySurfaceDescriptor {
      shader: None,
      textures: Vec::new(),
      library: Some(file.asset.clone()),
      declaration: XraySurfaceDeclaration::Scripted {
        function: pass.function().unwrap_or_default().to_owned(),
        program: pass.vertex_shader().to_owned(),
        is_alpha_tested: state.is_alpha_tested,
        is_blended: state.is_blended,
        is_depth_written: state.is_depth_written,
        is_wallmark: state.is_wallmark,
        script: file.logical_path.clone(),
      },
      draw: base.map_or(XraySurfaceDraw::Invisible, |base| {
        Self::find_water_draw(base).unwrap_or_else(|| Self::get_draw(base.state()))
      }),
      // A script binds textures by sampler, so it has no detail slot like a class.
      detail: None,
      terrain: None,
      samplers,
      bump: None,
      material: XrayMaterialDescriptor::DEFAULT_MATERIAL,
      environment: None,
      is_texture_clamped: false,
      // `r__dsgraph_build` sends the special pass to the distortion target for `distort(true)`, and to the light buffer
      // when the base pass has `emissive(true)`.
      is_distorting: special.is_some_and(|pass| pass.state().is_distorting),
      emission: special
        .filter(|_| base.is_some_and(|pass| pass.state().is_emissive))
        .map(|pass| Self::get_emission(pass.pixel_shader())),
      fade: base.and_then(|pass| Self::find_fade(pass.vertex_shader(), pass.pixel_shader())),
      is_shadowless: script.pass_of(XrayShaderPass::SHADOW_FUNCTION).is_none(),
      is_object_lod: false,
    })
  }

  /// Finds the pass `_lua_Create` compiles as the high quality base element: `normal_hq` when the script has one and
  /// the base texture's descriptor sets a detail, or else `normal`.
  fn find_base_pass<'a>(
    script: &'a XrayShaderScript,
    search: &XraySearch,
    scope: &XrayTextureScope,
    textures: &[String],
  ) -> Option<&'a XrayShaderPass> {
    let detailed: Option<&XrayShaderPass> = script.pass_of(XrayShaderPass::DETAILED_BASE_FUNCTION);
    let is_detailed = || {
      textures
        .first()
        .is_some_and(|base| XrayMaterialResolver::describe_texture(search, scope, base).is_detail_associated())
    };

    match detailed {
      Some(detailed) if is_detailed() => Some(detailed),
      _ => script.pass_of(XrayShaderPass::BASE_FUNCTION),
    }
  }

  /// Lists the textures a pass binds to its samplers, with parameters taken from the surface's textures by position.
  fn list_samplers(pass: &XrayShaderPass, textures: &[String]) -> Vec<XraySurfaceSampler> {
    let element: &str = pass.function().unwrap_or_default();

    pass
      .samplers()
      .iter()
      .filter_map(|sampler: &XrayShaderSampler| {
        let texture: &str = match sampler.texture() {
          XrayShaderSamplerTexture::Parameter { index, .. } => Self::find_parameter_texture(*index, textures)?,
          texture => texture.file()?,
        };

        Some(XraySurfaceSampler {
          element: element.to_owned(),
          name: sampler.name().to_owned(),
          texture: texture.to_owned(),
        })
      })
      .collect()
  }

  /// Finds the texture passed as a parameter of `_lua_Compile`: only the first two, because the detail texture after
  /// them is not resolved.
  fn find_parameter_texture(index: usize, textures: &[String]) -> Option<&str> {
    match index {
      Self::FIRST_TEXTURE_PARAMETER | Self::SECOND_TEXTURE_PARAMETER => textures
        .get(index - Self::FIRST_TEXTURE_PARAMETER)
        .map(String::as_str)
        .filter(|texture| !texture.is_empty()),
      _ => None,
    }
  }

  /// Returns the water draw mode of a pass with a water program, whose blend state alone looks like a plain surface's.
  ///
  /// It is soft when it blends: `water_soft` is the only water program of the vanilla engine that blends and reads the
  /// depth behind it, while plain `water` has `blend(false)`.
  fn find_water_draw(pass: &XrayShaderPass) -> Option<XraySurfaceDraw> {
    let program: &str = pass.vertex_shader();

    (program == Self::WATER_PROGRAM || program.starts_with(Self::WATER_VARIANT_PREFIX)).then_some(
      XraySurfaceDraw::Water {
        is_soft: pass.state().is_blended,
      },
    )
  }

  /// Returns the emission of a self-lit script, by the pixel program of its special pass.
  fn get_emission(pixel_program: &str) -> XraySurfaceEmission {
    if pixel_program.eq_ignore_ascii_case(Self::DIM_EMISSION_PROGRAM) {
      XraySurfaceEmission::Dim
    } else {
      XraySurfaceEmission::Bright
    }
  }

  /// Returns the fade of a pass by its programs, whose names ignore case as in the engine.
  ///
  /// Returns `None` for a pass that does not fade, or whose pixel program lights or distorts.
  fn find_fade(vertex_program: &str, pixel_program: &str) -> Option<XraySurfaceFade> {
    let is_facing: bool = if vertex_program.eq_ignore_ascii_case(Self::FACING_FADE_PROGRAM) {
      true
    } else if vertex_program.eq_ignore_ascii_case(Self::RIM_FADE_PROGRAM) {
      false
    } else {
      return None;
    };
    let is_alpha_only: bool = if pixel_program.eq_ignore_ascii_case(Self::ALPHA_ONLY_FADE_PROGRAM) {
      true
    } else if Self::TEXEL_FADE_PROGRAMS
      .iter()
      .any(|program| pixel_program.eq_ignore_ascii_case(program))
    {
      false
    } else {
      return None;
    };

    Some(XraySurfaceFade {
      is_facing,
      is_alpha_only,
    })
  }

  /// Returns the draw mode of a pass by its state.
  fn get_draw(state: &XrayShaderPassState) -> XraySurfaceDraw {
    let reference: u8 = state.alpha_reference.unwrap_or(0);

    if !state.is_blended {
      // A reference of zero discards nothing. DX10 and DX11 have no alpha test: the reference is a shader constant that
      // only a pixel shader with `clip` uses. On D3D9 a test against zero would cut only fully transparent texels.
      return if state.is_alpha_tested && reference > 0 {
        XraySurfaceDraw::AlphaTested { reference }
      } else {
        XraySurfaceDraw::Opaque
      };
    }

    match (state.blend_source, state.blend_destination) {
      // Keeps the destination and adds nothing.
      (Some(XrayShaderBlendFactor::Zero), Some(XrayShaderBlendFactor::One)) => XraySurfaceDraw::Invisible,
      // Overwrites the destination, so the pass does not really blend.
      (Some(XrayShaderBlendFactor::One), Some(XrayShaderBlendFactor::Zero)) => XraySurfaceDraw::Opaque,
      (Some(XrayShaderBlendFactor::SourceAlpha), Some(XrayShaderBlendFactor::One)) => XraySurfaceDraw::Added {
        is_weighted: true,
        reference,
      },
      (Some(XrayShaderBlendFactor::One), Some(XrayShaderBlendFactor::One)) => XraySurfaceDraw::Added {
        is_weighted: false,
        reference,
      },
      (Some(XrayShaderBlendFactor::DestinationColor), Some(XrayShaderBlendFactor::Zero)) => {
        XraySurfaceDraw::Multiplied { is_doubled: false }
      }
      (Some(XrayShaderBlendFactor::DestinationColor), Some(XrayShaderBlendFactor::SourceColor)) => {
        XraySurfaceDraw::Multiplied { is_doubled: true }
      }
      // Source alpha over its inverse, which is also the closest match for any equation not listed above.
      _ => XraySurfaceDraw::Blended { reference },
    }
  }
}
