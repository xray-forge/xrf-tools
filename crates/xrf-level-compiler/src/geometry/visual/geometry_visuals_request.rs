use xray_level::BuildPrjFile;

use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::geometry::split::geometry_splits::GeometrySplits;
use crate::geometry::surface::geometry_base_coordinates::GeometryBaseCoordinates;
use crate::geometry::surface::geometry_normals::GeometryNormals;
use crate::geometry::surface::geometry_tangents::GeometryTangents;
use crate::input::compiler_shaders::CompilerShaders;
use crate::input::compiler_texture::CompilerTexture;
use crate::light::lightmap::atlas::lightmap_faces::LightmapFaces;
use crate::light::point::light_color::LightColor;

/// Input of [`GeometryVisuals::build`](crate::geometry::visual::geometry_visuals::GeometryVisuals::build): the level's
/// mesh after the earlier phases, its splits, and the project.
#[derive(Clone, Copy, Debug)]
pub struct GeometryVisualsRequest<'a> {
  pub mesh: &'a GeometryMesh,
  pub normals: &'a GeometryNormals,
  pub coordinates: &'a GeometryBaseCoordinates,
  pub tangents: &'a GeometryTangents,
  pub splits: &'a GeometrySplits,
  pub project: &'a BuildPrjFile,
  pub shaders: &'a CompilerShaders,
  /// Textures of `build.prj` as xrLC loads them.
  pub textures: &'a [CompilerTexture],
  /// Light of each split vertex, or `None` for the neutral light.
  pub lights: Option<&'a [LightColor]>,
  /// Lightmap page and coordinates of each face, or `None` for the neutral lightmap.
  pub lightmaps: Option<&'a LightmapFaces>,
}
