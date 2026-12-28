use xray_chunk::ChunkDataSource;
use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_geometry::{BvhTracer, Tracer};
use xrf_job::parallel::prelude::*;
use xrf_math::glam::Vec3;
use xrf_math::{Matrix4x4, Vector3d};

use crate::cform::level_cform_geometry::LevelCformGeometry;
use crate::geom::level_geom_source::LevelGeomSource;
use crate::geom::vertex::level_vertex::LevelVertex;
use crate::level::visuals::level_visual::LevelVisual;
use crate::level::visuals::level_visuals_chunk::LevelVisualsChunk;
use crate::surface::level_surface_material::LevelSurfaceMaterial;

/// Game materials of a level's render surfaces, found by probing the collision form beneath them, since the compiled
/// level does not record them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelSurfaceMaterials {
  /// Tally of each entry, by its index in the shader table.
  pub surfaces: BTreeMap<u16, LevelSurfaceMaterial>,
  /// Number of visuals whose geometry could not be read and is in no tally.
  pub unread_visuals: usize,
}

impl LevelSurfaceMaterials {
  /// Distance along its normal, either side, a triangle's collision face is searched in, in metres. The two faces
  /// coincide except for xrLC's moves, and the nearest face is taken.
  pub const COLLISION_REACH: f32 = 0.05;

  /// Tallies the triangles of every drawable visual by the material of the collision face under their centres.
  ///
  /// Impostors are left out, since a billboard lies on nothing.
  pub fn survey<D: ChunkDataSource + Sync>(
    visuals: &LevelVisualsChunk,
    source: &LevelGeomSource<D>,
    collision: &LevelCformGeometry,
  ) -> Self {
    let lookup: CollisionLookup<'_> = CollisionLookup {
      tracer: collision.build_tracer(),
      collision,
    };

    // Added on one thread in the visuals' order, since a float sum depends on the order of its terms.
    let tallies: Vec<(u16, XrfResult<LevelSurfaceMaterial>)> = visuals
      .visuals
      .par_iter()
      .filter(|visual| visual.lod.is_none())
      .filter_map(|visual| {
        visual
          .geometry
          .as_ref()
          .map(|_| (visual.header.shader_id, Self::tally::<D>(visual, source, &lookup)))
      })
      .collect();
    let mut survey: Self = Self::default();

    for (shader, tally) in tallies {
      match tally {
        Ok(tally) => survey.surfaces.entry(shader).or_default().merge(tally),
        Err(_) => survey.unread_visuals += 1,
      }
    }

    survey
  }

  /// Tallies one visual's triangles at their place in the level.
  fn tally<D: ChunkDataSource>(
    visual: &LevelVisual,
    source: &LevelGeomSource<D>,
    lookup: &CollisionLookup<'_>,
  ) -> XrfResult<LevelSurfaceMaterial> {
    let mut tally: LevelSurfaceMaterial = LevelSurfaceMaterial::default();
    let Some(container) = &visual.geometry else {
      return Ok(tally);
    };
    let vertices: Vec<LevelVertex> = source.read_vertices(
      container.vertex_buffer_id,
      container.vertex_base,
      container.vertex_count,
    )?;
    let indices: Vec<u16> =
      source.read_indices(container.index_buffer_id, container.index_base, container.index_count)?;
    let placement: Option<&Matrix4x4> = visual.get_placement();
    let place = |index: u16| -> Option<Vector3d<f32>> {
      let position: &Vector3d<f32> = &vertices.get(usize::from(index))?.position;

      Some(placement.map_or(*position, |transform| transform.transform_point(position)))
    };

    for [first, second, third] in indices.as_chunks::<3>().0 {
      let (Some(a), Some(b), Some(c)) = (place(*first), place(*second), place(*third)) else {
        continue;
      };
      let cross: Vector3d<f32> = (&b - &a).cross(&(&c - &a));
      let length: f32 = cross.length();

      // A degenerate triangle covers nothing and faces nowhere.
      if !length.is_normal() {
        continue;
      }

      let normal: Vector3d<f32> = &cross / length;
      let centre: Vector3d<f32> = &(&(&a + &b) + &c) / 3.0;
      tally.add(f64::from(length) * 0.5, lookup.get_material(&centre, &normal));
    }

    Ok(tally)
  }
}

/// Collision form and a tracer over its faces.
struct CollisionLookup<'a> {
  tracer: BvhTracer,
  collision: &'a LevelCformGeometry,
}

impl CollisionLookup<'_> {
  /// Returns the material of the collision face under a triangle centred at `centre` with normal `normal`, if any.
  fn get_material(&self, centre: &Vector3d<f32>, normal: &Vector3d<f32>) -> Option<u16> {
    self
      .tracer
      .get_face_nearest_along(
        Vec3::from(centre),
        Vec3::from(normal),
        LevelSurfaceMaterials::COLLISION_REACH,
      )
      .map(|face| self.collision.get_faces()[face as usize].material)
  }
}
