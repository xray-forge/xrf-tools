use serde::Serialize;
use xrf_vfs::XrayAsset;

use crate::descriptor::{XrayMaterialBump, XrayMaterialDescriptor};
use crate::surface::{
  XraySurfaceDeclaration, XraySurfaceDetail, XraySurfaceDraw, XraySurfaceEmission, XraySurfaceFade, XraySurfaceSampler,
  XraySurfaceTerrain,
};

/// Drawing of one surface, resolved from its shader name and textures.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XraySurfaceDescriptor {
  /// Shader the surface names, spelled as in its level or mesh; `None` when it names none.
  pub shader: Option<String>,
  /// Textures the surface names, in order: the base first, then those its class binds.
  pub textures: Vec<String>,
  /// File the declaration was read from: the renderer script or `shaders.xr`; `None` when the surface names no shader
  /// or no library was found.
  pub library: Option<XrayAsset>,
  pub declaration: XraySurfaceDeclaration,
  /// Draw mode. A surface whose shader could not be resolved is opaque, as the DX11 renderer draws it with
  /// `stub_default.s`.
  pub draw: XraySurfaceDraw,
  /// Detail texture that modulates the diffuse colour.
  ///
  /// `None` for a scripted surface, a class the engine never details, a base texture whose descriptor names none, a
  /// terrain blender that names `$null`, and a blended surface, whose forward pass samples only the base.
  pub detail: Option<XraySurfaceDetail>,
  /// Four details and mask of a terrain class, `None` for any other class.
  pub terrain: Option<XraySurfaceTerrain>,
  /// Textures a script binds by sampler, over its base and `l_special` passes; empty for a surface drawn by a blender.
  pub samplers: Vec<XraySurfaceSampler>,
  /// Bump pair of the base texture's descriptor, for a class that binds one in a deferred pass.
  pub bump: Option<XrayMaterialBump>,
  /// Lighting model of the base texture's descriptor, `m_material`; the default for a scripted surface.
  pub material: f32,
  /// Cube that an environment-mapped class mixes in where the base's alpha is low, `oT2_Name`; `None` for a class
  /// without one.
  pub environment: Option<String>,
  /// Whether the base texture is sampled clamped rather than wrapped, `Texture clamp`.
  pub is_texture_clamped: bool,
  /// Whether the surface also draws into the distortion target, by an `l_special` pass with `distort(true)`.
  pub is_distorting: bool,
  /// Light of a self-lit surface, whose script has `emissive(true)` in the base pass and an `l_special` pass; `None`
  /// for any other.
  pub emission: Option<XraySurfaceEmission>,
  /// Fade of a surface whose script draws it unlit by its angle to the eye (`models\xdistort*`); `None` for any other.
  pub fade: Option<XraySurfaceFade>,
  /// Whether the surface casts no shadow: its script has no `l_point`, from which the deferred renderers compile the
  /// shadow element.
  pub is_shadowless: bool,
  /// Whether this is an object the level stores as a tree, `Object LOD` of `B_TREE`, drawn by `tree_s` and not moved by
  /// wind.
  pub is_object_lod: bool,
}

impl XraySurfaceDescriptor {
  /// Creates an opaque surface that binds no more than its base texture.
  pub fn opaque(library: Option<XrayAsset>, declaration: XraySurfaceDeclaration) -> Self {
    Self {
      shader: None,
      textures: Vec::new(),
      library,
      declaration,
      draw: XraySurfaceDraw::Opaque,
      detail: None,
      terrain: None,
      samplers: Vec::new(),
      bump: None,
      material: XrayMaterialDescriptor::DEFAULT_MATERIAL,
      environment: None,
      is_texture_clamped: false,
      is_distorting: false,
      emission: None,
      fade: None,
      is_shadowless: false,
      is_object_lod: false,
    }
  }

  /// Returns every texture the surface is drawn with; a texture named twice is listed twice.
  pub fn list_textures(&self) -> Vec<&str> {
    let bumps = self
      .bump
      .iter()
      .chain(self.detail.iter().filter_map(|detail| detail.bump.as_ref()))
      .flat_map(|bump| [&bump.bump.reference, &bump.companion.reference]);
    let terrain = self.terrain.iter().flat_map(|terrain| {
      std::iter::once(&terrain.mask).chain(terrain.layers.iter().flat_map(|layer| [&layer.reference, &layer.bump]))
    });

    self
      .textures
      .iter()
      .chain(self.detail.iter().map(|detail| &detail.reference))
      .chain(bumps)
      .chain(terrain)
      .chain(self.samplers.iter().map(|sampler| &sampler.texture))
      .chain(&self.environment)
      .map(String::as_str)
      .filter(|texture| !texture.is_empty())
      .collect()
  }

  /// Finds the texture a script binds to a sampler of an element.
  pub fn find_sampler(&self, element: &str, name: &str) -> Option<&str> {
    self
      .samplers
      .iter()
      .find(|it| it.element == element && it.name == name)
      .map(|it| it.texture.as_str())
      .filter(|it| !it.is_empty())
  }

  /// Sets the shader name and textures the surface was resolved from.
  pub fn resolved_from(mut self, shader: &str, textures: &[String]) -> Self {
    self.shader = Some(shader.to_owned());
    self.textures = textures.to_vec();

    self
  }
}
