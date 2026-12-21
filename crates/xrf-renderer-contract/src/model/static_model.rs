use xrf_material::XraySurfaceDescriptor;
use xrf_math::glam::{Vec3, Vec4};
use xrf_visual::{
  SectorSurface, VisualClusterTable, VisualClusters, VisualDrawRange, VisualGeometry, VisualPackage, VisualSkin,
};

use crate::model::section_bytes::read_pods;
use crate::model::static_layout::StaticLayout;
use crate::model::static_mesh_cluster::StaticMeshCluster;
use crate::model::static_model_part::StaticModelPart;
use crate::model::static_model_skin::StaticModelSkin;
use crate::model::static_vertex_words::StaticVertexWords;

/// How far past its declared sphere a skinned model is taken to reach, for its clusters: it moves with its bones, so
/// its clusters are culled by the model's whole sphere, widened, rather than by where they stand bound.
const SKINNED_REACH: f32 = 2.0;

/// A visual packed on a loader thread for the static scene: its submeshes' vertices end to end in the model layout,
/// the indices of each one's chosen level moved past the vertices before it, a part a submesh, its declared sphere,
/// which every object standing as it is culled and discarded by, and its skin where it moves with bones.
#[derive(Clone, Debug)]
pub struct StaticModel {
  pub words: Vec<u32>,
  pub indices: Vec<u32>,
  pub parts: Vec<StaticModelPart>,
  /// In its own space.
  pub sphere: Vec4,
  /// Its box's least and greatest corners in its own space, as the visual declares it.
  pub bounds: [Vec3; 2],
  /// How its vertices hang from its bones, for a visual still carrying its skin; `None` for one posed or rigid.
  pub skin: Option<StaticModelSkin>,
}

impl StaticModel {
  /// A visual packed with each submesh at `detail` down its collapse chain, zero its finest level and one its coarsest,
  /// dressed by its descriptor; `color_id` picks the flat colour drawn without textures. A submesh that did not pack is
  /// left out; one still carrying its skin keeps it, and is cut into clusters its whole model's sphere culls. Only the
  /// level drawn is cut into clusters: a progressive mesh holds hundreds that no part draws.
  pub fn pack_at(package: &VisualPackage, descriptors: &[XraySurfaceDescriptor], color_id: u16, detail: f32) -> Self {
    let declared_box = &package.description.declared_bounds.bounding_box;
    let sphere = &package.description.declared_bounds.bounding_sphere;
    let sphere: Vec4 = Vec4::new(sphere.center.x, sphere.center.y, sphere.center.z, sphere.radius);
    let is_skinned: bool = package
      .description
      .submeshes
      .iter()
      .any(|submesh| submesh.geometry().is_some_and(|geometry| geometry.skin.is_some()));
    let mut words: Vec<u32> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut links: Vec<u32> = Vec::new();
    let mut parts: Vec<StaticModelPart> = Vec::new();

    for (index, submesh) in package.description.submeshes.iter().enumerate() {
      let Some(geometry) = submesh.geometry() else {
        continue;
      };
      let vertex_base: u32 = (words.len() / StaticLayout::STRIDE as usize) as u32;
      let index_base: u32 = indices.len() as u32;
      let level: VisualDrawRange = Self::pick_level(geometry, detail);
      let stored: Vec<u16> = read_pods(&package.buffer, &geometry.indices);
      let packed: Vec<u32> = StaticVertexWords::pack_model_words(geometry, &package.buffer);
      let vertices: usize = packed.len() / StaticLayout::STRIDE as usize;
      let drawn: Vec<u32> = stored
        .iter()
        .skip(level.start as usize)
        .take(level.count as usize)
        .map(|index| u32::from(*index))
        .collect();

      // A part whose indices fall short of its count or past its vertices is left out: drawn, it would read another's.
      if drawn.len() != level.count as usize || drawn.iter().any(|it| *it as usize >= vertices) {
        log::warn!("Part {index} of a spawned model indexes past its vertices and is left out");

        continue;
      }

      if is_skinned {
        links.extend(Self::pack_links(geometry, &package.buffer, vertices));
      }

      words.extend(packed);
      indices.extend(drawn.iter().map(|it| it + vertex_base));
      parts.push(StaticModelPart {
        indices: index_base..index_base + level.count,
        clusters: if is_skinned {
          Self::list_reaching_clusters(level.count, index_base, sphere)
        } else {
          Self::cut_clusters(&drawn, &read_pods(&package.buffer, &geometry.positions), index_base)
        },
        surface: SectorSurface {
          shader_id: color_id,
          shader_name: submesh.shader_name.clone(),
          texture_name: submesh.texture_name.clone(),
          hemi: None,
        },
        descriptor: descriptors.get(index).cloned(),
      });
    }

    Self {
      words,
      indices,
      parts,
      sphere,
      bounds: [Vec3::from(&declared_box.min), Vec3::from(&declared_box.max)],
      skin: is_skinned.then_some(StaticModelSkin {
        links,
        bones: package.description.bones.len() as u32,
      }),
    }
  }

  /// The level `detail` picks down a geometry's collapse chain, as the viewers pick it: rounded to the nearest.
  fn pick_level(geometry: &VisualGeometry, detail: f32) -> VisualDrawRange {
    let coarsest: usize = geometry.detail_levels.len().saturating_sub(1);
    let chosen: usize = (detail.clamp(0.0, 1.0) * coarsest as f32).round() as usize;

    geometry
      .detail_levels
      .get(chosen)
      .copied()
      .unwrap_or_else(|| geometry.get_default_level())
  }

  /// Each vertex's links as two words: its four bones' indices as bytes, then their weights as bytes. A geometry
  /// without a skin hangs from nothing, which its vertices' zero weights say.
  fn pack_links(geometry: &VisualGeometry, buffer: &[u8], vertices: usize) -> Vec<u32> {
    let Some(skin) = &geometry.skin else {
      return vec![0; vertices * 2];
    };
    let bones: Vec<u16> = read_pods(buffer, &skin.indices);
    let weights: Vec<f32> = read_pods(buffer, &skin.weights);

    (0..vertices)
      .flat_map(|vertex| {
        let link = |at: usize| -> (u32, u32) {
          let bone: u32 = bones
            .get(vertex * VisualSkin::LINKS + at)
            .copied()
            .map_or(0, u32::from)
            .min(255);
          let weight: f32 = weights.get(vertex * VisualSkin::LINKS + at).copied().unwrap_or(0.0);

          (bone, (weight.clamp(0.0, 1.0) * 255.0).round() as u32)
        };
        let [a, b, c, d] = [link(0), link(1), link(2), link(3)];

        [
          a.0 | (b.0 << 8) | (c.0 << 16) | (d.0 << 24),
          a.1 | (b.1 << 8) | (c.1 << 16) | (d.1 << 24),
        ]
      })
      .collect()
  }

  /// The clusters the indices drawn of a geometry drawn as stored are cut into, each culled by its own sphere; `base`
  /// is where those indices start in the model's.
  fn cut_clusters(drawn: &[u32], positions: &[[f32; 3]], base: u32) -> Vec<StaticMeshCluster> {
    let mut table: VisualClusterTable = VisualClusterTable::default();

    table.push_run(drawn, positions, 0, drawn.len() as u32, VisualClusters::NO_DRAWABLE);

    table
      .get_ranges()
      .iter()
      .zip(table.get_spheres())
      .map(|(range, sphere)| StaticMeshCluster {
        first_index: range[0] + base,
        triangles: range[1],
        sphere: Vec4::from_array(*sphere),
      })
      .collect()
  }

  /// A level's indices cut into clusters in order, each culled by the model's whole sphere widened: what a geometry
  /// that moves is drawn by.
  fn list_reaching_clusters(count: u32, base: u32, sphere: Vec4) -> Vec<StaticMeshCluster> {
    let reach: Vec4 = sphere.truncate().extend(sphere.w * SKINNED_REACH);
    let triangles: u32 = count / 3;

    (0..triangles.div_ceil(VisualClusters::MAX_TRIANGLES))
      .map(|cluster| {
        let first: u32 = cluster * VisualClusters::MAX_TRIANGLES;

        StaticMeshCluster {
          first_index: base + first * 3,
          triangles: (triangles - first).min(VisualClusters::MAX_TRIANGLES),
          sphere: reach,
        }
      })
      .collect()
  }
}
