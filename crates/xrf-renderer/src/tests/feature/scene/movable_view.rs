//! A view's movable objects in the sun cascades: each cascade's cut is culled only when what its cull reads changed,
//! its kept lists drawn otherwise.

use xrf_math::glam;
use xrf_math::glam::Vec3;

use crate::camera::camera_view::CameraView;
use crate::context::gpu_context::GpuContext;
use crate::contract::feature::lighting::render_shadow_settings::{RENDER_MAX_SHADOW_CASCADES, RenderShadowSettings};
use crate::feature::scene::drawable::movable::movable_view::MovableView;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::host::level::spawn::model::static_object_transform::StaticObjectTransform;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::tests::scene::static_scene::static_scene_transforms::{Scene, at, stand};
use crate::tests::support::test_context::create_test_context;

/// A view from 30 m south of the movable object's place, looking north at it (`is_toward`) or away.
fn view(is_toward: bool) -> CameraView {
  let eye: Vec3 = Vec3::new(20.0, 0.0, 30.0);
  let look: Vec3 = if is_toward { Vec3::NEG_Z } else { Vec3::Z };

  CameraView::new(
    eye,
    glam::camera::rh::view::look_at_mat4(eye, eye + look, Vec3::Y),
    60.0,
    1.0,
    0.1,
    500.0,
  )
}

/// Cascade 2 alone drawn this frame, through `view`.
fn third(view: CameraView) -> [Option<CameraView>; RENDER_MAX_SHADOW_CASCADES] {
  [None, None, Some(view), None]
}

/// No cascade drawn this frame, each showing what an earlier one drew.
const UNDRAWN: [Option<CameraView>; RENDER_MAX_SHADOW_CASCADES] = [None; RENDER_MAX_SHADOW_CASCADES];

/// The view cull uniform over `scene`, its detail measured from `origin`.
fn params(scene: &StaticScene, origin: Vec3) -> StaticCullUniform {
  StaticCullUniform {
    row_count: scene.geometry.get_row_count(),
    batch_count: 12,
    lod_origin: origin.extend(1.0),
    ..StaticCullUniform::default()
  }
}

/// A view's movable objects over a scene standing one, with the view's shadow culls, framed one frame at a time.
struct Frames {
  context: GpuContext,
  scene: Scene,
  movable: MovableView,
  culls: ShadowCulls,
}

impl Frames {
  fn new(context: GpuContext) -> Self {
    let device: &wgpu::Device = &context.device;
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
    let scene: Scene = stand(device, &context.queue, &mut encoder);
    let movable: MovableView = MovableView::default();
    let culls: ShadowCulls = ShadowCulls::new(device);

    context.queue.submit([encoder.finish().0]);

    Self {
      context,
      scene,
      movable,
      culls,
    }
  }

  /// Prepares and commits a frame drawing the cascades `drawn` with `settings` and `params`, the movable slots the
  /// culls' only views, as a frame commits them; answers which cuts it culls.
  fn commit(
    &mut self,
    settings: &RenderShadowSettings,
    params: &StaticCullUniform,
    drawn: &[Option<CameraView>; RENDER_MAX_SHADOW_CASCADES],
  ) -> [bool; RENDER_MAX_SHADOW_CASCADES] {
    let device: &wgpu::Device = &self.context.device;
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
    let statics: &StaticScene = &self.scene.scene;

    self.movable.prepare(statics, Some(settings));
    self.culls.begin(statics.cull.get_list_bytes());
    self.movable.add_slots(&mut self.culls, settings);
    self.culls.reserve(device);
    self
      .movable
      .commit(&mut encoder, &mut self.culls, (statics, params), drawn);
    self.context.queue.submit([encoder.finish().0]);

    std::array::from_fn(|cascade| self.movable.is_culled(cascade))
  }

  /// Commits a frame drawing cascade 2 through `view`, with default settings and the eye at the view's.
  fn commit_third(&mut self, view: CameraView) -> [bool; RENDER_MAX_SHADOW_CASCADES] {
    let params: StaticCullUniform = params(&self.scene.scene, view.position);

    self.commit(&RenderShadowSettings::default(), &params, &third(view))
  }

  fn move_to(&mut self, x: f32) {
    self.scene.scene.update_transforms(&[StaticObjectTransform {
      handle: self.scene.movable,
      transform: at(x),
      is_teleport: false,
    }]);
  }
}

#[test]
fn culls_a_cut_once_then_draws_its_kept_lists_while_nothing_it_reads_changed() {
  let Some(context) = create_test_context("to cull movable objects") else {
    return;
  };
  let mut frames: Frames = Frames::new(context);

  assert_eq!(
    frames.commit_third(view(true)),
    [false, false, true, false],
    "only the cascade drawn"
  );
  assert_eq!(
    frames.commit_third(view(true)),
    [false; 4],
    "a still frame runs no cull"
  );
}

#[test]
fn culls_again_once_a_movable_change_reaches_the_cascade_and_not_before() {
  let Some(context) = create_test_context("to cull movable objects") else {
    return;
  };
  let mut frames: Frames = Frames::new(context);

  frames.commit_third(view(false));
  frames.move_to(25.0);

  assert_eq!(
    frames.commit_third(view(false)),
    [false; 4],
    "it moved where the cascade does not reach"
  );

  frames.commit_third(view(true));
  frames.move_to(21.0);

  assert!(frames.commit_third(view(true))[2], "it moved within the cascade");
}

#[test]
fn culls_again_once_the_fit_the_detail_or_the_scene_changed() {
  let Some(context) = create_test_context("to cull movable objects") else {
    return;
  };
  let mut frames: Frames = Frames::new(context);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let toward: CameraView = view(true);
  let eye: Vec3 = toward.position;

  frames.commit_third(toward);

  let moved: CameraView = CameraView {
    view: glam::camera::rh::view::look_at_mat4(eye + Vec3::X, eye + Vec3::X + Vec3::NEG_Z, Vec3::Y),
    ..toward
  };

  assert!(frames.commit_third(moved)[2], "the fit moved");
  assert!(
    frames.commit(&settings, &params(&frames.scene.scene, eye + Vec3::Y), &third(moved))[2],
    "the eye the detail is measured from moved"
  );

  let detail: StaticCullUniform = StaticCullUniform {
    discard_below: 0.5,
    ..params(&frames.scene.scene, eye + Vec3::Y)
  };

  assert!(
    frames.commit(&settings, &detail, &third(moved))[2],
    "the discard changed"
  );

  let static_object = frames.scene.static_object;

  frames.scene.scene.remove_object(static_object);

  assert!(
    frames.commit(&settings, &detail, &third(moved))[2],
    "the scene's rows moved"
  );
}

// Another light's shadows may have the lists made anew in a frame no cascade is drawn in, and the next frame finds them
// standing again, with nothing in them.
#[test]
fn culls_again_once_its_lists_were_made_anew_while_the_cascade_was_not_drawn() {
  let Some(context) = create_test_context("to cull movable objects") else {
    return;
  };
  let mut frames: Frames = Frames::new(context);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let params: StaticCullUniform = params(&frames.scene.scene, view(true).position);

  frames.commit_third(view(true));

  assert_eq!(frames.commit(&settings, &params, &UNDRAWN), [false; 4]);
  assert!(!frames.commit_third(view(true))[2], "its lists stood");

  frames.culls.release();
  frames.commit(&settings, &params, &UNDRAWN);

  assert!(frames.commit_third(view(true))[2], "its lists were made anew");
}

#[test]
fn culls_again_after_an_abandoned_frame_a_release_or_a_cut_let_go() {
  let Some(context) = create_test_context("to cull movable objects") else {
    return;
  };
  let mut frames: Frames = Frames::new(context);

  frames.commit_third(view(true));
  frames.movable.abandon_frame();

  assert!(
    frames.commit_third(view(true))[2],
    "the frame that culled was never submitted"
  );
  assert!(!frames.commit_third(view(true))[2]);

  frames.movable.release();

  assert!(frames.commit_third(view(true))[2], "released");

  // Two cascades asked for: cascade 2's cut lets its lists go, and culls into new ones once asked for again.
  let two: RenderShadowSettings = RenderShadowSettings {
    cascades: vec![20.0, 40.0],
    ..RenderShadowSettings::default()
  };
  let params: StaticCullUniform = params(&frames.scene.scene, view(true).position);

  assert_eq!(frames.commit(&two, &params, &third(view(true))), [false; 4]);
  assert!(frames.commit_third(view(true))[2], "its lists let go");
}
