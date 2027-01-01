use xrf_math::glam::{Vec3, Vec4};
use xrf_mesh::MeshSkin;

use crate::model::static_mesh_cluster::StaticMeshCluster;
use crate::model::static_mesh_description::StaticMeshDescription;
use crate::model::static_model_description::StaticModelDescription;
use crate::model::static_model_part::StaticModelPart;
use crate::model::static_model_skin::StaticModelSkin;
use crate::model::vertex_layout::VertexLayout;

/// Radius of a skinned model's cull sphere, as a multiple of its own.
///
/// Its bones move the clusters, so each is culled by this widened sphere of the whole model.
const SKINNED_REACH: f32 = 2.0;

/// Model packed for the static scene on a loader thread.
///
/// The meshes' vertices lie end to end in the model layout, and the indices of each are offset to match. Every object
/// that uses the model is culled by its sphere.
#[derive(Clone, Debug)]
pub struct StaticModel {
  pub words: Vec<u32>,
  pub indices: Vec<u32>,
  pub parts: Vec<StaticModelPart>,
  /// Bounding sphere in model space, as centre and radius.
  pub sphere: Vec4,
  /// Smallest and largest corner of the bounding box, in model space.
  pub bounds: [Vec3; 2],
  /// Bone links of the vertices of a skinned model, or `None` for any other.
  pub skin: Option<StaticModelSkin>,
}

impl StaticModel {
  /// Packs a model. `color_id` numbers the flat colour it is drawn in without textures.
  ///
  /// A mesh that indexes past its vertices is left out.
  pub fn pack(description: StaticModelDescription<'_>, color_id: u16) -> Self {
    let StaticModelDescription {
      meshes,
      sphere,
      bounds,
      bones,
    } = description;
    let mut words: Vec<u32> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut links: Vec<u32> = Vec::new();
    let mut parts: Vec<StaticModelPart> = Vec::new();

    for (index, mesh) in meshes.into_iter().enumerate() {
      let vertex_base: u32 = (words.len() / VertexLayout::STRIDE as usize) as u32;
      let index_base: u32 = indices.len() as u32;
      let packed: Vec<u32> = Self::pack_words(&mesh);
      let vertices: usize = packed.len() / VertexLayout::STRIDE as usize;

      // Drawn, an index past the mesh's vertices would read another mesh's.
      let Some(drawn) = mesh
        .indices
        .get(mesh.drawn)
        .filter(|drawn| drawn.iter().all(|it| (*it as usize) < vertices))
      else {
        log::warn!("Mesh {index} of a model indexes past its vertices and is left out");

        continue;
      };
      let count: u32 = drawn.len() as u32;

      if bones.is_some() {
        links.extend(Self::pack_links(mesh.skin, vertices));
      }

      words.extend(packed);
      indices.extend(drawn.iter().map(|it| it + vertex_base));
      parts.push(StaticModelPart {
        indices: index_base..index_base + count,
        clusters: if bones.is_some() {
          Self::list_reaching_clusters(count, index_base, sphere)
        } else {
          StaticMeshCluster::cut(&words, &indices, index_base..index_base + count)
        },
        color_id,
        material: mesh.material,
      });
    }

    Self {
      words,
      indices,
      parts,
      sphere,
      bounds,
      skin: bones.map(|bones| StaticModelSkin { links, bones }),
    }
  }

  /// Packs a mesh's vertices into `VertexLayout::STRIDE` words each.
  ///
  /// After the position come binormal, normal and tangent, packed by [`VertexLayout::pack_direction`], then the base
  /// coordinate as two floats.
  fn pack_words(mesh: &StaticMeshDescription<'_>) -> Vec<u32> {
    let mut packed: Vec<u32> = Vec::with_capacity(mesh.positions.len() * VertexLayout::STRIDE as usize);

    for ((((position, binormal), normal), tangent), [u, v]) in mesh
      .positions
      .iter()
      .zip(mesh.binormals)
      .zip(mesh.normals)
      .zip(mesh.tangents)
      .zip(mesh.uvs)
    {
      let mut words: [u32; VertexLayout::STRIDE as usize] = [0; VertexLayout::STRIDE as usize];

      words[VertexLayout::POSITION..VertexLayout::BINORMAL].copy_from_slice(&position.map(f32::to_bits));
      words[VertexLayout::BINORMAL] = VertexLayout::pack_direction(*binormal);
      words[VertexLayout::NORMAL] = VertexLayout::pack_direction(*normal);
      words[VertexLayout::TANGENT] = VertexLayout::pack_direction(*tangent);
      words[VertexLayout::UV] = u.to_bits();
      words[VertexLayout::EXTRA] = v.to_bits();
      packed.extend_from_slice(&words);
    }

    packed
  }

  /// Packs each vertex's links as two words: its four bone indices as bytes, then their weights as bytes.
  ///
  /// A mesh without a `skin` gets zero weights.
  fn pack_links(skin: Option<&MeshSkin>, vertices: usize) -> Vec<u32> {
    let Some(skin) = skin else {
      return vec![0; vertices * 2];
    };

    skin
      .bones
      .iter()
      .zip(&skin.weights)
      .flat_map(|(bones, weights)| {
        [
          u32::from_le_bytes(bones.map(|it| it.min(255) as u8)),
          u32::from_le_bytes(weights.map(|it| (it.clamp(0.0, 1.0) * 255.0).round() as u8)),
        ]
      })
      .collect()
  }

  /// Cuts a skinned geometry's indices into clusters in order, each culled by the widened sphere of the whole model.
  fn list_reaching_clusters(count: u32, base: u32, sphere: Vec4) -> Vec<StaticMeshCluster> {
    let reach: Vec4 = sphere.truncate().extend(sphere.w * SKINNED_REACH);
    let triangles: u32 = count / 3;

    (0..triangles.div_ceil(StaticMeshCluster::MAX_TRIANGLES))
      .map(|cluster| {
        let first: u32 = cluster * StaticMeshCluster::MAX_TRIANGLES;

        StaticMeshCluster {
          first_index: base + first * 3,
          triangles: (triangles - first).min(StaticMeshCluster::MAX_TRIANGLES),
          sphere: reach,
        }
      })
      .collect()
  }
}
