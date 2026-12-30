use xray_level::{BuildCformFile, LevelLightsFile};

use crate::geometry::level::geometry_level_request::GeometryLevelRequest;
use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::geometry::surface::geometry_base_coordinates::GeometryBaseCoordinates;
use crate::geometry::surface::geometry_normals::GeometryNormals;
use crate::input::compiler_shaders::CompilerShaders;
use crate::ray::ray_tracing::RayTracing;

/// Input of [`crate::light::bake::light_baker::LightBaker::bake`]: a compile's request and its geometry so far.
#[derive(Clone, Copy)]
pub(crate) struct LightBakeInput<'a> {
  pub(crate) level: &'a GeometryLevelRequest<'a>,
  /// Tracer of the lightmaps' and implicit maps' shadow rays.
  pub(crate) tracing: &'a RayTracing,
  /// Welded, optimised and tessellated mesh.
  pub(crate) mesh: &'a GeometryMesh,
  pub(crate) normals: &'a GeometryNormals,
  pub(crate) coordinates: &'a GeometryBaseCoordinates,
  pub(crate) shaders: &'a CompilerShaders,
  /// Contents of `build.cform`, which the shadow rays trace through.
  pub(crate) ray_model: &'a BuildCformFile,
  /// Contents of `build.lights`.
  pub(crate) lights: &'a LevelLightsFile,
}
