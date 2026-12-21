use std::sync::Arc;

use xrf_extension::XrayExtension;
use xrf_shaders::{
  XrayShaderBlendFactor, XrayShaderPass, XrayShaderPassState, XrayShaderSampler, XrayShaderSamplerTexture,
  XrayShaderScript,
};
use xrf_vfs::{XrayAsset, XraySearch};

use crate::material::{XrayMaterialDescriptor, XrayMaterialResolver};
use crate::surface::{
  XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDraw, XraySurfaceEmission, XraySurfaceFade,
  XraySurfaceSampler, XraySurfaceScriptFile,
};
use crate::texture::XrayTextureScope;

/// The renderer shader script a surface's name resolves to, which the engine prefers over the blender library.
pub(crate) struct XraySurfaceScript;

impl XraySurfaceScript {
  /// Where the DX10 and DX11 renderers load their scripts from, `getShaderPath()`'s `r3\` under `$game_shaders$`
  /// (`xrRender_R2/r2.h`): the renderer the vanilla engine runs by default, and the one a surface is described for.
  pub(crate) const SHADER_SCRIPT_DIRECTORY: &'static str = "shaders\\r3";

  /// The positions of `t_base` and `t_second` in a script function's parameters, after the compiler.
  const FIRST_TEXTURE_PARAMETER: usize = 1;
  const SECOND_TEXTURE_PARAMETER: usize = 2;

  /// The delimiter a shader name separates its directory with, which the undecoration replaces.
  const NAME_DELIMITER: char = '\\';

  /// What the undecoration replaces it with, so `effects\lightplanes` is looked up as `effects_lightplanes`.
  const NAMESPACE_DELIMITER: char = '_';

  /// The engine's water program (`shaders/r3/water.vs`), and what every variant of it is named behind: vanilla's
  /// `water_soft`, the extended tree's `water_regular`, `water_studen`, `water_ryaska` and `water_underground`.
  const WATER_PROGRAM: &'static str = "water";
  const WATER_VARIANT_PREFIX: &'static str = "water_";

  /// The logical path of the script a shader of this name would be read from: an `.s` file, the extension `LS_Load`
  /// filters the directory by.
  pub(crate) fn resolve_logical_path(shader_name: &str) -> String {
    format!(
      "{}\\{}.{}",
      Self::SHADER_SCRIPT_DIRECTORY,
      shader_name.replace(Self::NAME_DELIMITER, &Self::NAMESPACE_DELIMITER.to_string()),
      XrayExtension::S
    )
  }

  /// The script the roots answer a shader of this name with, or `None` for a name with no script or one that does not
  /// parse.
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

  /// How a surface drawn by the script `file` holds is drawn, its textures read within `scope`.
  pub(crate) fn describe(
    search: &XraySearch,
    scope: &XrayTextureScope,
    file: &XraySurfaceScriptFile,
    textures: &[String],
  ) -> Option<XraySurfaceDescriptor> {
    let script: &XrayShaderScript = &file.script;
    let base: Option<&XrayShaderPass> = Self::find_base_pass(script, search, scope, textures);
    let special: Option<&XrayShaderPass> = script.pass_of(XrayShaderPass::SPECIAL_FUNCTION);
    // `_lua_HasShader`: a script is the shader when it declares either; one with only a special pass draws nothing
    // into the scene itself.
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
      // A script binds its own samplers by name, so nothing here is the detail texture the library's classes bind.
      detail: None,
      terrain: None,
      samplers,
      bump: None,
      material: XrayMaterialDescriptor::DEFAULT_MATERIAL,
      environment: None,
      is_texture_clamped: false,
      // `r__dsgraph_build`: the special pass goes to the distortion when it says `distort(true)`, and to the light
      // gathered when the base pass says `emissive(true)`.
      is_distorting: special.is_some_and(|pass| pass.state().is_distorting),
      emission: special
        .filter(|_| base.is_some_and(|pass| pass.state().is_emissive))
        .map(|pass| XraySurfaceEmission::of_program(pass.pixel_shader())),
      fade: base.and_then(|pass| XraySurfaceFade::of_programs(pass.vertex_shader(), pass.pixel_shader())),
      is_shadowless: script.pass_of(XrayShaderPass::SHADOW_FUNCTION).is_none(),
      is_object_lod: false,
    })
  }

  /// The pass `_lua_Create` compiles the high quality base element from: `normal_hq` where the script declares one and
  /// the base texture's descriptor names a detail, `normal` otherwise.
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

  /// The texture files one pass binds, each by its sampler, a parameter read from the surface's textures by position.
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

  /// `_lua_Compile`'s first two texture arguments, by position; the detail texture after them is not resolved.
  fn find_parameter_texture(index: usize, textures: &[String]) -> Option<&str> {
    match index {
      Self::FIRST_TEXTURE_PARAMETER | Self::SECOND_TEXTURE_PARAMETER => textures
        .get(index - Self::FIRST_TEXTURE_PARAMETER)
        .map(String::as_str)
        .filter(|texture| !texture.is_empty()),
      _ => None,
    }
  }

  /// Water, for a pass drawn by a water program, which no blend state tells apart from a plain surface. Soft where
  /// it blends: `water_soft` is vanilla's one blended program and the only one reading the depth behind it, while
  /// vanilla's plain `water` draws `blend(false)`.
  fn find_water_draw(pass: &XrayShaderPass) -> Option<XraySurfaceDraw> {
    let program: &str = pass.vertex_shader();

    (program == Self::WATER_PROGRAM || program.starts_with(Self::WATER_VARIANT_PREFIX)).then_some(
      XraySurfaceDraw::Water {
        is_soft: pass.state().is_blended,
      },
    )
  }

  /// The pass the script declares, as the draw the renderer compiles from it.
  fn get_draw(state: &XrayShaderPassState) -> XraySurfaceDraw {
    let reference: u8 = state.alpha_reference.unwrap_or(0);

    if !state.is_blended {
      // A reference of zero discards nothing. DX10 and DX11 have no alpha test state at all - the reference is bound
      // as a shader constant and only a pixel shader calling `clip` acts on it - and a reference of zero would leave
      // even the D3D9 path with nothing to cut but fully transparent texels.
      return if state.is_alpha_tested && reference > 0 {
        XraySurfaceDraw::AlphaTested { reference }
      } else {
        XraySurfaceDraw::Opaque
      };
    }

    match (state.blend_source, state.blend_destination) {
      // Keeps what is behind and adds nothing of its own.
      (Some(XrayShaderBlendFactor::Zero), Some(XrayShaderBlendFactor::One)) => XraySurfaceDraw::Invisible,
      // Writes its own colour outright, which is the equation of a pass that is not really blending.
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
      // Source alpha over its inverse, and everything else a script writes: the ordinary composite, which is the one
      // answer that is wrong in the fewest ways for an equation this does not name.
      _ => XraySurfaceDraw::Blended { reference },
    }
  }
}
