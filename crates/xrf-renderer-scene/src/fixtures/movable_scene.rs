use std::sync::Arc;

use xrf_material::{Material, StandardMaterial};
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{
  RenderAssetSource, RenderModel, RenderObject, StaticMeshCluster, StaticModel, StaticModelMobility, StaticModelPart,
  StaticModelPlace, VertexLayout,
};
use xrf_renderer_core::{FrameEncoder, ProxyAllocator, ProxyHandle};

use crate::fixtures::test_source::EmptySource;
use crate::fixtures::test_workers::create_workers;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::texture::texture_cache::TextureCache;

fn create_model() -> StaticModel {
  StaticModel {
    words: vec![0; VertexLayout::STRIDE as usize * 3],
    indices: vec![0, 1, 2],
    parts: vec![StaticModelPart {
      indices: 0..3,
      clusters: vec![StaticMeshCluster {
        first_index: 0,
        triangles: 1,
        sphere: Vec4::new(0.0, 0.0, 0.0, 1.0),
      }],
      color_id: 0,
      material: Material::Standard(StandardMaterial {
        base_color_texture: Some(String::from("test")),
        ..StandardMaterial::DEFAULT
      }),
    }],
    sphere: Vec4::new(0.0, 0.0, 0.0, 1.0),
    bounds: [Vec3::splat(-1.0), Vec3::ONE],
    skin: None,
  }
}

/// Returns the transform of an object standing at `x`.
pub fn at(x: f32) -> Mat4 {
  Mat4::from_translation(Vec3::new(x, 0.0, 0.0))
}

/// A static scene with one static object at 10 and one movable one at 20.
pub struct MovableScene {
  pub scene: StaticScene,
  pub static_object: ProxyHandle<RenderObject>,
  pub movable: ProxyHandle<RenderObject>,
}

/// Creates the scene with both objects added through `encoder`.
pub fn create_movable_scene(device: &wgpu::Device, queue: &wgpu::Queue, encoder: &mut FrameEncoder) -> MovableScene {
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device);
  let (mut models, mut objects): (ProxyAllocator<RenderModel>, ProxyAllocator<RenderObject>) =
    (ProxyAllocator::new(), ProxyAllocator::new());
  let model: ProxyHandle<RenderModel> = models.allocate();
  let (static_object, movable) = (objects.allocate(), objects.allocate());

  scene
    .add_model(
      &mut StaticItemContext {
        device,
        encoder,
        textures: &mut textures,
        source: &source,
      },
      model,
      &create_model(),
    )
    .expect("the model is added");

  for (object, handle, mobility) in [
    (1, static_object, StaticModelMobility::Static),
    (2, movable, StaticModelMobility::Movable),
  ] {
    let place: StaticModelPlace = StaticModelPlace {
      object,
      transform: at(object as f32 * 10.0),
      lighting: None,
      group: 0,
      mobility,
    };

    scene
      .add_object(device, encoder, handle, model, &place)
      .expect("the object is added");
  }

  MovableScene {
    scene,
    static_object,
    movable,
  }
}
