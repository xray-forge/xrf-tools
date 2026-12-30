use std::path::PathBuf;

use xrf_collections::HashMap;
use xrf_dds::{DdsEncoding, DdsFile, DdsMetadata, DdsMipChain, DdsMipmaps, ImageFormat, Quality};
use xrf_editor_core::assets::{AssetMountState, FileStamp};
use xrf_environment::WeatherDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;
use xrf_material::{XrayMaterialDescriptor, XraySurfaceDeclaration, XraySurfaceDescriptor};
use xrf_mesh::Mesh;
use xrf_mesh_xray_import::XrayMaterialName;
use xrf_renderer_contract::{
  RenderAssetSource, RenderLevelDetails, RenderLevelParticles, RenderLevelSource, RenderLevelSpawn,
  RenderSpawnCategory, RenderSpawnModel, RenderSpawnModels, RenderSpawnObject, StaticObjectHemisphere,
};
use xrf_vfs::{XrayAsset, XrayRoots};
use xrf_visual::{LightDescription, SectorPackage, VisualPacker, VisualShape};
use xrf_world::{WorldLevelSource, WorldLevelWeather};

use crate::describe::TextureDescription;
use crate::surface::{TextureSurfaceAlpha, TextureSurfaceShape, TexturesShowRequest};

/// Texture on a body as a renderer scene of one object and no level.
///
/// The texture and its bump pair are read from the files its description located.
pub(crate) struct TextureRenderSource {
  assets: AssetMountState,
  roots: XrayRoots,
  /// Reference of the texture on the body's face.
  reference: String,
  material: Option<XrayMaterialDescriptor>,
  /// Located file of every sampled texture, by reference; `None` for a missing one.
  files: HashMap<String, Option<XrayAsset>>,
  /// Roots and file stamps at creation, so an edited file is read again.
  scope: String,
  shape: TextureSurfaceShape,
  tiling: f32,
  alpha: TextureSurfaceAlpha,
  aspect: f32,
}

impl TextureRenderSource {
  /// Index of the body, the scene's only object.
  const BODY_OBJECT: u32 = 0;

  /// Extent of the bodies, chosen so all three frame alike under one camera.
  const SHAPE_EXTENT: f32 = 2.0;

  /// Thickness of the plane as a fraction of its extent.
  const SLAB_THICKNESS: f32 = 0.02;

  /// Box face that shows the plane's texture: `+z`, facing the camera.
  const PLANE_FACE: usize = 4;

  /// Creates the requested body with the texture `description` located, reading files through `assets`.
  pub(crate) fn new(description: &TextureDescription, request: &TexturesShowRequest, assets: AssetMountState) -> Self {
    let mut files: HashMap<String, Option<XrayAsset>> =
      HashMap::from([(description.reference.clone(), description.texture.clone())]);

    if let Some(bump) = description
      .material
      .as_ref()
      .and_then(|material| material.bump.as_ref())
    {
      for input in [&bump.bump, &bump.companion] {
        files.insert(input.reference.clone(), input.resolution.get_asset().cloned());
      }
    }

    let mut stamps: Vec<(String, Option<FileStamp>)> = files
      .values()
      .flatten()
      .map(|asset| {
        let stamp: Option<FileStamp> = asset
          .to_physical_path()
          .and_then(|path| FileStamp::read(&path).ok().flatten());

        (asset.get_logical_path().as_str().to_owned(), stamp)
      })
      .collect();

    stamps.sort_by(|a, b| a.0.cmp(&b.0));

    Self {
      assets,
      scope: format!("{:?} {stamps:?}", description.roots),
      roots: description.roots.clone(),
      reference: description.reference.clone(),
      material: description.material.clone(),
      files,
      shape: request.shape,
      tiling: request.tiling,
      alpha: request.alpha,
      aspect: request.aspect,
    }
  }

  /// Builds the body's meshes, each with its surface: the texture's face or the plain edge of the plane.
  fn build_meshes(&self) -> Vec<(Mesh, XraySurfaceDescriptor)> {
    let face = |mesh: Mesh| (self.dress(mesh), self.get_face_surface());
    let edge = |mesh: Mesh| {
      (
        mesh,
        XraySurfaceDescriptor::opaque(None, XraySurfaceDeclaration::Undeclared),
      )
    };

    match self.shape {
      TextureSurfaceShape::Plane => VisualShape::create_box(
        Self::SHAPE_EXTENT,
        Self::SHAPE_EXTENT,
        Self::SHAPE_EXTENT * Self::SLAB_THICKNESS,
      )
      .into_iter()
      .enumerate()
      .map(|(index, mesh)| {
        if index == Self::PLANE_FACE {
          face(mesh)
        } else {
          edge(mesh)
        }
      })
      .collect(),
      TextureSurfaceShape::Sphere => VisualShape::create_sphere(Self::SHAPE_EXTENT / 2.0, 96, 64)
        .into_iter()
        .map(face)
        .collect(),
      TextureSurfaceShape::Cube => VisualShape::create_box(
        Self::SHAPE_EXTENT * 0.8,
        Self::SHAPE_EXTENT * 0.8,
        Self::SHAPE_EXTENT * 0.8,
      )
      .into_iter()
      .map(face)
      .collect(),
    }
  }

  /// Assigns the texture to a mesh and repeats it `tiling` times.
  fn dress(&self, mut mesh: Mesh) -> Mesh {
    mesh.material = Some(
      XrayMaterialName {
        texture: self.reference.clone(),
        shader: String::new(),
      }
      .to_string(),
    );
    mesh.uvs = mesh
      .uvs
      .iter()
      .map(|[u, v]| [u * self.tiling, v * self.tiling])
      .collect();
    mesh
  }

  /// Returns the surface of the texture's face: the requested alpha mode with the descriptor's bump pair and material.
  fn get_face_surface(&self) -> XraySurfaceDescriptor {
    XraySurfaceDescriptor {
      textures: vec![self.reference.clone()],
      draw: self.alpha.to_draw(),
      bump: self.material.as_ref().and_then(|material| material.bump.clone()),
      material: self
        .material
        .as_ref()
        .map_or(XrayMaterialDescriptor::DEFAULT_MATERIAL, |material| material.material),
      ..XraySurfaceDescriptor::opaque(None, XraySurfaceDeclaration::Undeclared)
    }
  }

  /// Returns the body's transform at the origin, with the plane scaled to the texture's proportions.
  fn get_transform(&self) -> [f32; 16] {
    let (width, height): (f32, f32) = match self.shape {
      TextureSurfaceShape::Plane if self.aspect >= 1.0 => (1.0, 1.0 / self.aspect),
      TextureSurfaceShape::Plane if self.aspect > 0.0 => (self.aspect, 1.0),
      _ => (1.0, 1.0),
    };

    [
      width, 0.0, 0.0, 0.0, 0.0, height, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
  }

  /// Reads a located file: a loose one from disk by its path, since a standalone texture is never mounted, and an
  /// archived one through the roots.
  fn read_located(&self, asset: &XrayAsset) -> XrfResult<Vec<u8>> {
    let path: Option<PathBuf> = asset.to_physical_path();

    match path {
      Some(path) => Ok(xrf_fs::read(path)?),
      None => self
        .assets
        .search(&self.roots)
        .map_err(XrfError::invalid)?
        .read_asset(asset),
    }
  }

  /// Converts a cube or volume texture to one flat RGBA8 picture of its unfolded faces; any other texture is returned
  /// as stored.
  fn flatten(bytes: Vec<u8>) -> XrfResult<Vec<u8>> {
    let metadata: DdsMetadata = DdsFile::read_metadata_from_bytes(&bytes)?;

    if !metadata.is_cubemap && !metadata.is_volume {
      return Ok(bytes);
    }

    let picture: RgbaImage = DdsFile::read_from_bytes(&bytes)?.decode_rgba(0)?;

    DdsEncoding::new(ImageFormat::Rgba8Unorm, Quality::Fast)
      .encode(&DdsMipChain::build(picture, DdsMipmaps::Disabled)?)?
      .write_to_bytes()
  }
}

impl RenderAssetSource for TextureRenderSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    &self.scope
  }

  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    let Some(Some(asset)) = self.files.get(reference) else {
      return Ok(None);
    };

    Self::flatten(self.read_located(asset)?).map(Some)
  }
}

impl RenderLevelSource for TextureRenderSource {
  fn get_sector_count(&self) -> u32 {
    0
  }

  fn get_surfaces(&self) -> &[XraySurfaceDescriptor] {
    &[]
  }
}

impl WorldLevelSource for TextureRenderSource {
  fn pack_sector(&self, sector: u32) -> XrfResult<SectorPackage> {
    Err(XrfError::not_found(format!("A texture has no sector {sector}")))
  }

  fn read_lights(&self) -> XrfResult<Vec<LightDescription>> {
    Ok(Vec::new())
  }

  fn read_weather(&self) -> XrfResult<WorldLevelWeather> {
    Ok(WorldLevelWeather::default())
  }

  fn read_weather_cycle(&self, name: &str) -> XrfResult<Vec<WeatherDescriptor>> {
    Err(XrfError::not_found(format!("A texture plays no weather '{name}'")))
  }

  fn read_spawn(&self) -> XrfResult<RenderLevelSpawn> {
    Ok(RenderLevelSpawn {
      visuals: vec![self.reference.clone()],
      objects: vec![RenderSpawnObject {
        index: Self::BODY_OBJECT,
        group: RenderSpawnCategory::Props.into(),
        visual: 0,
        transform: self.get_transform(),
      }],
      detail: 0.0,
    })
  }

  /// Returns the body under each name, without a skeleton.
  fn read_spawn_models(&self, names: &[String], _: Option<&str>) -> XrfResult<RenderSpawnModels> {
    let (meshes, surfaces): (Vec<Mesh>, Vec<XraySurfaceDescriptor>) = self.build_meshes().into_iter().unzip();

    Ok(RenderSpawnModels {
      models: names
        .iter()
        .map(|name| RenderSpawnModel {
          name: name.clone(),
          package: VisualPacker::pack_meshes(meshes.clone()),
          surfaces: surfaces.clone(),
          skeleton: None,
        })
        .collect(),
      failures: Vec::new(),
    })
  }

  /// Returns open sky on every side, since no level shades the body.
  fn get_fallback_hemisphere(&self) -> Option<StaticObjectHemisphere> {
    Some(StaticObjectHemisphere::OPEN)
  }

  fn read_details(&self) -> XrfResult<Option<RenderLevelDetails>> {
    Ok(None)
  }

  fn read_particles(&self) -> XrfResult<Option<RenderLevelParticles>> {
    Ok(None)
  }
}
