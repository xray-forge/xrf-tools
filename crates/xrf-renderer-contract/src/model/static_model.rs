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

/// Radius of a skinned model's cull sphere, as a multiple of its declared one.
///
/// Its bones move the clusters, so each is culled by this widened sphere of the whole model.
const SKINNED_REACH: f32 = 2.0;

/// Visual packed for the static scene on a loader thread.
///
/// The submeshes' vertices lie end to end in the model layout, and each submesh's indices of the chosen level are
/// offset to match. Every object that uses the model is culled by its declared sphere.
#[derive(Clone, Debug)]
pub struct StaticModel {
  pub words: Vec<u32>,
  pub indices: Vec<u32>,
  pub parts: Vec<StaticModelPart>,
  /// Declared bounding sphere in model space, as centre and radius.
  pub sphere: Vec4,
  /// Smallest and largest corner of the declared bounding box, in model space.
  pub bounds: [Vec3; 2],
  /// Bone links of the vertices for a visual that is still skinned, or `None` for a posed or rigid one.
  pub skin: Option<StaticModelSkin>,
}

impl StaticModel {
  /// Packs a visual at `detail`, from 0 for its finest level to 1 for its coarsest.
  ///
  /// `descriptors` gives the surface of each submesh, and `color_id` the flat colour drawn without textures. A submesh
  /// that did not pack is left out. Only the chosen level is cut into clusters, as a progressive mesh holds hundreds of
  /// levels.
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

      // Drawn, an index past the part's vertices would read another part's.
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

  /// Returns the detail level nearest to `detail`, as the viewers choose it.
  fn pick_level(geometry: &VisualGeometry, detail: f32) -> VisualDrawRange {
    let coarsest: usize = geometry.detail_levels.len().saturating_sub(1);
    let chosen: usize = (detail.clamp(0.0, 1.0) * coarsest as f32).round() as usize;

    geometry
      .detail_levels
      .get(chosen)
      .copied()
      .unwrap_or_else(|| geometry.get_default_level())
  }

  /// Packs each vertex's links as two words: its four bone indices as bytes, then their weights as bytes.
  ///
  /// A geometry without a skin gets zero weights.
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

  /// Cuts a rigid geometry's drawn indices into clusters, each with its own sphere; `base` is their start in the
  /// model's indices.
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

  /// Cuts a skinned geometry's indices into clusters in order, each culled by the widened sphere of the whole model.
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
