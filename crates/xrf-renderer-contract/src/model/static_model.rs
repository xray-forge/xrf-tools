use xrf_material::Material;
use xrf_math::glam::{Vec3, Vec4};
use xrf_mesh::MeshSkin;
use xrf_visual::{VisualDrawRange, VisualGeometry, VisualMesh, VisualPackage, VisualPart};

use crate::model::static_mesh_cluster::StaticMeshCluster;
use crate::model::static_model_part::StaticModelPart;
use crate::model::static_model_skin::StaticModelSkin;
use crate::model::vertex_layout::VertexLayout;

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
  /// `materials` gives the material of each submesh, and `color_id` the flat colour drawn without textures. A submesh
  /// past the `materials` has the default one, and one that did not pack is left out. Only the chosen level is cut into
  /// clusters, as a progressive mesh holds hundreds of levels.
  pub fn pack_at(package: &VisualPackage, materials: &[Material], color_id: u16, detail: f32) -> Self {
    let declared_box = &package.description.declared_bounds.bounding_box;
    let sphere = &package.description.declared_bounds.bounding_sphere;
    let sphere: Vec4 = Vec4::new(sphere.center.x, sphere.center.y, sphere.center.z, sphere.radius);
    let is_skinned: bool = package
      .description
      .submeshes
      .iter()
      .any(|submesh| submesh.geometry().is_some_and(|geometry| geometry.is_skinned));
    let mut words: Vec<u32> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut links: Vec<u32> = Vec::new();
    let mut parts: Vec<StaticModelPart> = Vec::new();

    for VisualPart {
      submesh,
      geometry,
      mesh,
    } in package.list_drawn()
    {
      let vertex_base: u32 = (words.len() / VertexLayout::STRIDE as usize) as u32;
      let index_base: u32 = indices.len() as u32;
      let level: VisualDrawRange = Self::pick_level(geometry, detail);
      let packed: Vec<u32> = Self::pack_words(mesh);
      let vertices: usize = packed.len() / VertexLayout::STRIDE as usize;

      // Drawn, an index past the part's vertices would read another part's.
      let Some(drawn) = mesh
        .indices
        .get(level.start as usize..level.start as usize + level.count as usize)
        .filter(|drawn| drawn.iter().all(|it| (*it as usize) < vertices))
      else {
        log::warn!(
          "Part {} of a spawned model indexes past its vertices and is left out",
          submesh.index
        );

        continue;
      };

      if is_skinned {
        links.extend(Self::pack_links(mesh.skin.as_ref(), vertices));
      }

      words.extend(packed);
      indices.extend(drawn.iter().map(|it| it + vertex_base));
      parts.push(StaticModelPart {
        indices: index_base..index_base + level.count,
        clusters: if is_skinned {
          Self::list_reaching_clusters(level.count, index_base, sphere)
        } else {
          StaticMeshCluster::cut(&words, &indices, index_base..index_base + level.count)
        },
        color_id,
        material: materials.get(submesh.index as usize).cloned().unwrap_or_default(),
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

  /// Packs a spawned model's posed vertices, already in renderer space, into `VertexLayout::STRIDE` words each.
  ///
  /// After the position come binormal, normal and tangent, packed by [`VertexLayout::pack_direction`], then the base
  /// coordinate as two floats.
  fn pack_words(mesh: &VisualMesh) -> Vec<u32> {
    let mut packed: Vec<u32> = Vec::with_capacity(mesh.positions.len() * VertexLayout::STRIDE as usize);

    for ((((position, binormal), normal), tangent), [u, v]) in mesh
      .positions
      .iter()
      .zip(&mesh.binormals)
      .zip(&mesh.normals)
      .zip(&mesh.tangents)
      .zip(&mesh.uvs)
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
  /// A part without a `skin` gets zero weights.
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
