//! Movable object transform and lighting updates in the static scene: position, rows, last frame's transform and
//! hemisphere cube, without counting a content change.

use std::sync::Arc;

use xrf_math::glam::{Mat4, UVec4, Vec3, Vec4};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_visual::SectorSurface;

use crate::frame::frame_encoder::FrameEncoder;
use crate::host::level::spawn::model::static_model_mobility::StaticModelMobility;
use crate::host::level::spawn::model::static_model_place::StaticModelPlace;
use crate::host::level::spawn::model::static_object_lighting::StaticObjectLighting;
use crate::host::level::spawn::model::static_object_transform::StaticObjectTransform;
use crate::host::render_asset_source::RenderAssetSource;
use crate::scene::static_scene::draw::slot::static_row::StaticRow;
use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;
use crate::scene::static_scene::item::model::static_model::StaticModel;
use crate::scene::static_scene::item::model::static_model_part::StaticModelPart;
use crate::scene::static_scene::item::model::static_model_proxy::StaticModelProxy;
use crate::scene::static_scene::item::object::static_object_proxy::StaticObjectProxy;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::item::static_place::StaticPlace;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::texture::texture_cache::TextureCache;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_workers::create_workers;

/// Creates a one-triangle, one-part model.
fn create_model() -> StaticModel {
  StaticModel {
    words: vec![0; StaticLayout::STRIDE as usize * 3],
    indices: vec![0, 1, 2],
    parts: vec![StaticModelPart {
      indices: (0, 3),
      clusters: vec![(0, 1, Vec4::new(0.0, 0.0, 0.0, 1.0))],
      surface: SectorSurface {
        shader_id: 0,
        shader_name: Some(String::from("models/part")),
        texture_name: Some(String::from("test")),
        hemi: None,
      },
      descriptor: None,
    }],
    sphere: Vec4::new(0.0, 0.0, 0.0, 1.0),
    bounds: [Vec3::splat(-1.0), Vec3::ONE],
    skin: None,
  }
}

pub(crate) fn at(x: f32) -> Mat4 {
  Mat4::from_translation(Vec3::new(x, 0.0, 0.0))
}

/// Returns a transform as three row-major 3x4 rows, as the bones arena holds it.
fn rows_of(transform: Mat4) -> [Vec4; 3] {
  let rows: Mat4 = transform.transpose();

  [rows.x_axis, rows.y_axis, rows.z_axis]
}

/// Scene with one model, a static object at 10 m along `x` and a movable one at 20 m.
pub(crate) struct Scene {
  pub scene: StaticScene,
  pub static_object: ProxyHandle<StaticObjectProxy>,
  pub movable: ProxyHandle<StaticObjectProxy>,
}

pub(crate) fn stand(device: &wgpu::Device, queue: &wgpu::Queue, encoder: &mut FrameEncoder) -> Scene {
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device, queue);
  let (mut models, mut objects): (ProxyAllocator<StaticModelProxy>, ProxyAllocator<StaticObjectProxy>) =
    (ProxyAllocator::new(), ProxyAllocator::new());
  let model: ProxyHandle<StaticModelProxy> = models.allocate();
  let (static_object, movable) = (objects.allocate(), objects.allocate());

  scene
    .add_model(
      &mut StaticItemContext {
        device,
        queue,
        encoder,
        textures: &mut textures,
        source: &source,
      },
      model,
      &create_model(),
    )
    .unwrap();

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

    scene.add_object(device, queue, handle, model, &place).unwrap();
  }

  Scene {
    scene,
    static_object,
    movable,
  }
}

/// Reads back `size` bytes of `buffer` at `offset` once queued work finishes.
fn read_back(device: &wgpu::Device, queue: &wgpu::Queue, buffer: &wgpu::Buffer, offset: u64, size: u64) -> Vec<u8> {
  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("static scene transforms readback"),
    size,
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

  encoder.copy_buffer_to_buffer(buffer, offset, &readback, 0, size);
  queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let bytes: Vec<u8> = readback.slice(..).get_mapped_range().unwrap().to_vec();

  bytes
}

/// Uploads the scene frame and reads back the movable object's place and its last frame's transform.
fn read_movable(device: &wgpu::Device, queue: &wgpu::Queue, scene: &mut StaticScene) -> (StaticPlace, [Vec4; 3]) {
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  scene.prepare_draws(device, queue, &mut encoder);
  queue.submit([encoder.finish().0]);

  let place: u32 = scene.list_movable().next().unwrap().1.place.get_offset();
  let size: u64 = size_of::<StaticPlace>() as u64;
  let place: StaticPlace = bytemuck::pod_read_unaligned(&read_back(
    device,
    queue,
    scene.geometry.places.get_buffer(),
    u64::from(place) * size,
    size,
  ));
  let rows: [Vec4; 3] = bytemuck::pod_read_unaligned(&read_back(
    device,
    queue,
    scene.geometry.bones.get_buffer(),
    u64::from(place.skin.x) * 16,
    48,
  ));

  (place, rows)
}

#[test]
fn updates_a_movable_object_s_transform_without_counting_a_change_and_lets_a_static_one_be() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let Scene {
    mut scene,
    static_object,
    movable,
  } = stand(device, queue, &mut encoder);
  let contents: usize = scene.get_contents();

  scene.update_transforms(&[
    StaticObjectTransform {
      handle: movable,
      transform: at(25.0),
      is_teleport: false,
    },
    StaticObjectTransform {
      handle: static_object,
      transform: at(15.0),
      is_teleport: false,
    },
  ]);

  assert_eq!(
    scene.get_contents(),
    contents,
    "a transform update changes nothing a cache holds"
  );
  assert!(!scene.is_changed_since(contents, |_| true));
  assert_eq!(scene.get_transform_updates(), 1);
  assert_eq!(scene.get_object_sphere(2), Some(Vec4::new(25.0, 0.0, 0.0, 1.0)));
  assert_eq!(
    scene.get_object_sphere(1),
    Some(Vec4::new(10.0, 0.0, 0.0, 1.0)),
    "a static object's transform is never updated"
  );
  assert_eq!(scene.get_pools().movable_objects, 1);

  let handles: Vec<ProxyHandle<StaticRow>> = scene
    .list_movable()
    .flat_map(|(_, object)| object.rows.clone())
    .collect();
  let rows: Vec<StaticRow> = handles
    .into_iter()
    .map(|row| *scene.geometry.get_row_mut(row).unwrap())
    .collect();

  assert!(
    rows
      .iter()
      .all(|row| row.sphere == Vec4::new(25.0, 0.0, 0.0, 1.0) && row.band & StaticRow::MOVABLE != 0),
    "{rows:?}"
  );

  queue.submit([encoder.finish().0]);
}

/// Whether a sphere stands within a metre and a half of `x` along the `x` axis.
fn near(x: f32) -> impl Fn(Vec4) -> bool {
  move |sphere: Vec4| (sphere.x - x).abs() < 1.5
}

// A draw of a moved object holds it where it left and must show it where it went: both are its change, nothing else.
#[test]
fn logs_a_moved_object_where_it_left_and_where_it_went_and_nowhere_else() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let Scene { mut scene, movable, .. } = stand(device, queue, &mut encoder);
  let since: usize = scene.get_movable_contents();

  assert!(
    !scene.is_movable_changed_since(since, |_| true),
    "a still frame logs nothing"
  );

  scene.update_transforms(&[StaticObjectTransform {
    handle: movable,
    transform: at(25.0),
    is_teleport: false,
  }]);

  assert!(scene.is_movable_changed_since(since, near(20.0)), "where it left");
  assert!(scene.is_movable_changed_since(since, near(25.0)), "where it went");
  assert!(!scene.is_movable_changed_since(since, near(60.0)), "nowhere else");

  queue.submit([encoder.finish().0]);
}

#[test]
fn logs_a_teleported_object_where_it_left_and_where_it_landed() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let Scene { mut scene, movable, .. } = stand(device, queue, &mut encoder);
  let since: usize = scene.get_movable_contents();

  scene.update_transforms(&[StaticObjectTransform {
    handle: movable,
    transform: at(90.0),
    is_teleport: true,
  }]);

  assert!(scene.is_movable_changed_since(since, near(20.0)));
  assert!(scene.is_movable_changed_since(since, near(90.0)));
  assert!(!scene.is_movable_changed_since(since, near(55.0)));

  queue.submit([encoder.finish().0]);
}

#[test]
fn logs_a_movable_object_s_pose_and_not_a_static_one_s() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let Scene {
    mut scene,
    static_object,
    movable,
  } = stand(device, queue, &mut encoder);
  let since: usize = scene.get_movable_contents();

  scene.write_pose(static_object, &[], &[]);

  assert_eq!(
    scene.get_movable_contents(),
    since,
    "a static object's pose is no movable change"
  );

  scene.write_pose(movable, &[], &[]);

  assert!(
    scene.is_movable_changed_since(since, near(20.0)),
    "its pose changes its shadow"
  );

  queue.submit([encoder.finish().0]);
}

#[test]
fn logs_a_movable_object_added_and_removed_and_not_a_static_one() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let Scene {
    mut scene,
    static_object,
    movable,
  } = stand(device, queue, &mut encoder);

  assert!(
    scene.is_movable_changed_since(0, near(20.0)),
    "the movable object's add"
  );
  assert!(
    !scene.is_movable_changed_since(0, near(10.0)),
    "the static object's add is not"
  );

  let since: usize = scene.get_movable_contents();

  scene.remove_object(static_object);

  assert_eq!(
    scene.get_movable_contents(),
    since,
    "a static object's remove is no movable change"
  );

  scene.remove_object(movable);

  assert!(
    scene.is_movable_changed_since(since, near(20.0)),
    "the movable object's remove"
  );
  assert_eq!(scene.get_movable_count(), 0);
  assert_eq!(scene.list_movable().count(), 0);

  queue.submit([encoder.finish().0]);
}

#[test]
fn keeps_a_movable_object_s_last_frame_transform_for_its_motion() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let Scene { mut scene, movable, .. } = stand(device, queue, &mut encoder);

  queue.submit([encoder.finish().0]);

  // Stood, it came from nowhere: its last frame's transform is where it stands.
  let (place, previous): (StaticPlace, [Vec4; 3]) = read_movable(device, queue, &mut scene);

  assert_eq!(place.skin.w, StaticPlace::MOVABLE, "rigid, and movable");
  assert_eq!(place.skin & UVec4::new(0, u32::MAX, u32::MAX, 0), UVec4::ZERO);
  assert_eq!(previous, rows_of(at(20.0)));

  // Carried, it moves from where it was drawn the frame before.
  scene.update_transforms(&[StaticObjectTransform {
    handle: movable,
    transform: at(21.0),
    is_teleport: false,
  }]);

  let (place, previous): (StaticPlace, [Vec4; 3]) = read_movable(device, queue, &mut scene);

  assert_eq!(place.transform, at(21.0));
  assert_eq!(
    previous,
    rows_of(at(20.0)),
    "its motion runs from the last frame's place"
  );

  // A frame without a transform update settles it: at rest, it draws no motion.
  let (_, previous): (StaticPlace, [Vec4; 3]) = read_movable(device, queue, &mut scene);

  assert_eq!(previous, rows_of(at(21.0)));

  // Teleported, it draws no motion from where it stood.
  scene.update_transforms(&[StaticObjectTransform {
    handle: movable,
    transform: at(90.0),
    is_teleport: true,
  }]);

  let (place, previous): (StaticPlace, [Vec4; 3]) = read_movable(device, queue, &mut scene);

  assert_eq!(place.transform, at(90.0));
  assert_eq!(previous, rows_of(at(90.0)), "a teleported object streaks nothing");
}

#[test]
fn updates_a_movable_object_s_lighting_which_a_later_transform_update_keeps() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let Scene {
    mut scene,
    static_object,
    movable,
  } = stand(device, queue, &mut encoder);

  queue.submit([encoder.finish().0]);

  let (contents, movable_contents): (usize, usize) = (scene.get_contents(), scene.get_movable_contents());
  // Every face full, a byte each, and the sky share's own bits.
  let lit: UVec4 = UVec4::new(u32::MAX, 0xFFFF, 0.25_f32.to_bits(), 1);

  scene.update_lighting(&[
    StaticObjectLighting {
      handle: movable,
      lighting: Some(([1.0; 6], 0.25)),
    },
    StaticObjectLighting {
      handle: static_object,
      lighting: Some(([1.0; 6], 0.25)),
    },
  ]);

  assert_eq!(scene.get_contents(), contents, "lighting changes nothing a cache holds");
  assert_eq!(
    scene.get_movable_contents(),
    movable_contents,
    "lighting moves no shadow"
  );
  assert_eq!(scene.get_transform_updates(), 0);

  let (place, _): (StaticPlace, [Vec4; 3]) = read_movable(device, queue, &mut scene);

  assert_eq!(place.cube, lit);
  assert_eq!(place.transform, at(20.0), "it stands where it stood");

  scene.update_transforms(&[StaticObjectTransform {
    handle: movable,
    transform: at(22.0),
    is_teleport: false,
  }]);

  let (place, _): (StaticPlace, [Vec4; 3]) = read_movable(device, queue, &mut scene);

  assert_eq!(place.transform, at(22.0));
  assert_eq!(place.cube, lit, "a transform update keeps the lighting written last");
}

#[test]
fn skips_a_lighting_update_of_an_object_gone() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let Scene { mut scene, movable, .. } = stand(device, queue, &mut encoder);

  scene.remove_object(movable);

  let (contents, movable_contents): (usize, usize) = (scene.get_contents(), scene.get_movable_contents());

  scene.update_lighting(&[StaticObjectLighting {
    handle: movable,
    lighting: None,
  }]);

  assert_eq!(
    (scene.get_contents(), scene.get_movable_contents()),
    (contents, movable_contents)
  );

  queue.submit([encoder.finish().0]);
}
