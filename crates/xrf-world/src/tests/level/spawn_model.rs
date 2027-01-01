use std::sync::Arc;

use xrf_material::{Material, StandardMaterial};
use xrf_renderer_contract::StaticModel;
use xrf_visual::{VisualDrawRange, VisualGeometry, VisualMesh, VisualSubmesh};

use crate::host::spawn::world_spawn_model::WorldSpawnModel;
use crate::tests::fixtures::TestLevelSource;

fn create_submesh(index: u32) -> VisualSubmesh {
  VisualSubmesh {
    index,
    model_type: 0,
    model_type_label: String::new(),
    texture_name: None,
    shader_name: None,
    content: VisualGeometry {
      vertex_count: 3,
      index_count: 9,
      is_skinned: false,
      detail_levels: vec![
        VisualDrawRange { start: 0, count: 9 },
        VisualDrawRange { start: 3, count: 6 },
        VisualDrawRange { start: 6, count: 3 },
      ],
      bounds: TestLevelSource::create_bounds(),
    }
    .into(),
  }
}

#[test]
fn packs_the_nearest_detail_level_of_each_submesh_in_its_own_material() {
  let mesh: Arc<VisualMesh> = Arc::new(VisualMesh {
    positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    normals: vec![[0.0, 0.0, 1.0]; 3],
    tangents: vec![[1.0, 0.0, 0.0]; 3],
    binormals: vec![[0.0, 1.0, 0.0]; 3],
    uvs: vec![[0.0; 2]; 3],
    skin: None,
    indices: vec![0, 1, 2, 1, 2, 0, 2, 0, 1],
  });
  let painted: Material = Material::Standard(StandardMaterial {
    base_color_texture: Some(String::from("painted")),
    ..StandardMaterial::DEFAULT
  });
  let mut model: WorldSpawnModel = TestLevelSource::create_model("painted");

  // The first submesh could not be read, so the second keeps its place in the list of materials.
  model.package.description.submeshes = (0..3).map(create_submesh).collect();
  model.package.meshes = vec![None, Some(Arc::clone(&mesh)), Some(mesh)];
  model.materials = vec![Material::default(), painted.clone()];

  let drawn = |detail: f32| -> Vec<u32> { model.pack(0, detail).indices };
  let packed: StaticModel = model.pack(0, 0.0);

  assert_eq!(drawn(0.0).len(), 18);
  assert_eq!(drawn(0.6), [1, 2, 0, 2, 0, 1, 4, 5, 3, 5, 3, 4]);
  assert_eq!(drawn(1.0), [2, 0, 1, 5, 3, 4]);
  assert_eq!(
    packed.parts.iter().map(|part| &part.material).collect::<Vec<_>>(),
    [&painted, &Material::default()]
  );
}
