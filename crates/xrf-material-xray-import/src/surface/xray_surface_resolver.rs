use std::sync::Arc;

use xray_chunk::ChunkReader;
use xray_shaders::{ShaderBlender, ShaderLibraryFile};
use xrf_error::XrfResult;
use xrf_material::{
  XrayDetailUsage, XrayMaterialBump, XrayMaterialDescriptor, XrayMaterialDetail, XraySurfaceDeclaration,
  XraySurfaceDescriptor, XraySurfaceDetail, XraySurfaceDraw, XrayTextureScope,
};
use xrf_vfs::{XrayAsset, XrayAssetType, XraySearch};

use crate::surface::rule::{
  XraySurfaceAlpha, XraySurfaceBumpRule, XraySurfaceDetailRule, XraySurfaceRule, XraySurfaceTerrainRule,
};
use crate::surface::{XraySurfaceScript, XraySurfaceScripts};
use crate::xray_material_resolver::XrayMaterialResolver;

/// Resolves surfaces from their shader names and textures.
///
/// The shader library is read when the resolver is opened, and each renderer script when a surface first names it.
pub struct XraySurfaceResolver {
  search: XraySearch,
  scope: XrayTextureScope,
  source: XraySurfaceSource,
  scripts: XraySurfaceScripts,
}

impl XraySurfaceResolver {
  /// Path of the blender library: the root of the game data, beside `gamemtl.xr`
  /// (`Layers/xrRender/ResourceManager_Loader.cpp`).
  pub const SHADER_LIBRARY_LOGICAL_PATH: &'static str = XrayAssetType::SHADER_LIBRARY_PATH;

  /// Opens a resolver that reads textures within `scope`.
  ///
  /// A shader library that is missing or cannot be read is reported by each surface that needs it.
  pub fn open(search: &XraySearch, scope: XrayTextureScope) -> Self {
    let Some(asset) = search.find(Self::SHADER_LIBRARY_LOGICAL_PATH).ok().flatten() else {
      return Self {
        search: search.clone(),
        scope,
        source: XraySurfaceSource::Absent,
        scripts: XraySurfaceScripts::default(),
      };
    };

    Self {
      search: search.clone(),
      scope,
      source: match Self::read(search, &asset) {
        Ok(library) => XraySurfaceSource::Read { asset, library },
        Err(error) => XraySurfaceSource::Unreadable {
          asset,
          reason: error.to_string(),
        },
      },
      scripts: XraySurfaceScripts::default(),
    }
  }

  /// Describes the surface with this shader and these textures.
  pub fn describe(&self, shader_name: &str, textures: &[String]) -> XraySurfaceDescriptor {
    if shader_name.is_empty() {
      return XraySurfaceDescriptor::opaque(None, XraySurfaceDeclaration::Undeclared);
    }

    self
      .describe_named(shader_name, textures)
      .resolved_from(shader_name, textures)
  }

  /// Describes the surface of a model's submesh, whose shader the engine compiles against the one texture it names.
  pub fn describe_submesh(&self, shader_name: Option<&str>, texture_name: Option<&str>) -> XraySurfaceDescriptor {
    let textures: Vec<String> = texture_name.map(str::to_owned).into_iter().collect();

    self.describe(shader_name.unwrap_or_default(), &textures)
  }

  /// Describes a surface without recording its shader name and textures.
  fn describe_named(&self, shader_name: &str, textures: &[String]) -> XraySurfaceDescriptor {
    // The engine looks for a script first, and one replaces the library's class: by class alone, glows and wall marks
    // would be opaque black.
    if let Some(scripted) = self
      .scripts
      .get(&self.search, shader_name)
      .and_then(|file| XraySurfaceScript::describe(&self.search, &self.scope, &file, textures))
    {
      return scripted;
    }

    let (asset, library): (&XrayAsset, &ShaderLibraryFile) = match &self.source {
      XraySurfaceSource::Absent => return XraySurfaceDescriptor::opaque(None, XraySurfaceDeclaration::NoLibrary),
      XraySurfaceSource::Unreadable { asset, reason } => {
        let declaration: XraySurfaceDeclaration = XraySurfaceDeclaration::Unreadable { reason: reason.clone() };

        return XraySurfaceDescriptor::opaque(Some(asset.clone()), declaration);
      }
      XraySurfaceSource::Read { asset, library } => (asset, library),
    };

    let Some(blender) = library.find_blender(shader_name) else {
      return XraySurfaceDescriptor::opaque(Some(asset.clone()), XraySurfaceDeclaration::Undefined);
    };

    self.describe_blender(asset, blender, textures)
  }

  /// Describes the surface the deferred renderer compiles from a blender.
  fn describe_blender(&self, asset: &XrayAsset, blender: &ShaderBlender, textures: &[String]) -> XraySurfaceDescriptor {
    let class: String = blender.class.tag();
    let Some(rule) = XraySurfaceRule::of(blender.class) else {
      return XraySurfaceDescriptor::opaque(Some(asset.clone()), XraySurfaceDeclaration::Unmodelled { class });
    };

    let alpha: XraySurfaceAlpha = rule.read(blender);
    let draw: XraySurfaceDraw = rule.draw(blender, alpha);
    let is_deferred: bool = XraySurfaceRule::is_deferred(draw);
    let base: Option<XrayMaterialDescriptor> = blender
      .base_texture(textures)
      .map(|base| XrayMaterialResolver::describe_texture(&self.search, &self.scope, base));
    let bump: Option<XrayMaterialBump> = base
      .as_ref()
      .filter(|_| is_deferred && XraySurfaceBumpRule::is_bumped(blender.class))
      .and_then(|descriptor| descriptor.bump.clone());

    XraySurfaceDescriptor {
      shader: None,
      textures: Vec::new(),
      library: Some(asset.clone()),
      declaration: XraySurfaceDeclaration::Described {
        class,
        is_alpha_used: alpha.is_used,
        alpha_reference: alpha.reference,
        is_strict_sorting: alpha.is_strict_sorting,
      },
      draw,
      detail: base
        .as_ref()
        .filter(|_| is_deferred)
        .and_then(|descriptor| self.describe_detail(blender, descriptor, bump.is_some())),
      terrain: XraySurfaceTerrainRule::describe(blender, blender.base_texture(textures)),
      samplers: Vec::new(),
      bump,
      material: base.map_or(XrayMaterialDescriptor::DEFAULT_MATERIAL, |descriptor| {
        descriptor.material
      }),
      environment: rule.environment(blender),
      is_texture_clamped: rule.is_texture_clamped(blender),
      is_distorting: false,
      emission: None,
      fade: None,
      is_shadowless: false,
      is_object_lod: rule.is_object_lod(blender),
    }
  }

  /// Returns the detail texture of a blender's class, with the tiling from the base texture's descriptor.
  ///
  /// The detail has a bump pair when its usage includes bump and the surface itself has one.
  fn describe_detail(
    &self,
    blender: &ShaderBlender,
    descriptor: &XrayMaterialDescriptor,
    is_bumped: bool,
  ) -> Option<XraySurfaceDetail> {
    let rule: XraySurfaceDetailRule = XraySurfaceDetailRule::of(blender.class)?;
    let associated: &XrayMaterialDetail = descriptor
      .detail
      .as_ref()
      .filter(|_| descriptor.is_detail_associated())?;
    let reference: String = rule.reference(blender, &associated.name)?.to_owned();
    // `r2_detail_bump`, which can turn this off, is on by default (`Blender_Recorder.cpp`).
    let is_detail_bumped: bool = is_bumped
      && matches!(
        associated.usage,
        Some(XrayDetailUsage::Bump | XrayDetailUsage::DiffuseAndBump)
      );
    let bump: Option<XrayMaterialBump> = is_detail_bumped
      .then(|| XrayMaterialResolver::describe_texture(&self.search, &self.scope, &reference).bump)
      .flatten();

    Some(XraySurfaceDetail {
      bump,
      reference,
      scale: associated.scale,
    })
  }

  fn read(search: &XraySearch, asset: &XrayAsset) -> XrfResult<Arc<ShaderLibraryFile>> {
    search.read_parsed(asset, |bytes| {
      ShaderLibraryFile::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
    })
  }
}

/// Shader library as the resolver found it.
enum XraySurfaceSource {
  Absent,
  Unreadable {
    asset: XrayAsset,
    reason: String,
  },
  Read {
    asset: XrayAsset,
    library: Arc<ShaderLibraryFile>,
  },
}
