use xrf_math::glam::{Mat4, Vec2, Vec3, Vec4};
use xrf_renderer_contract::{CameraJump, CameraJumps, CameraView, RenderAntialiasing, RenderViewOptions};

use crate::feature::image::exposure::adaptation::pre_exposure::PreExposure;
use crate::feature::image::resolve::fsr::fsr_dispatch::FsrDispatch;
use crate::feature::image::resolve::fsr::fsr_uniform::FsrUniform;
use crate::feature::image::resolve::resolve_feature::ResolveFeature;
use crate::feature::image::resolve::temporal::temporal_frame::TemporalFrame;
use crate::feature::image::resolve::temporal::temporal_uniform::TemporalUniform;
use crate::feature::image::resolve::temporal_jitter::TemporalJitter;
use crate::feature::image::resolve::upscale::upscale_stage::UpscaleStage;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_frame_end::ViewFrameEnd;
use crate::feature::view::view_restart::ViewRestart;

#[test]
fn halton_places_samples_as_the_radical_inverse_of_their_index() {
  assert_eq!(TemporalJitter::halton(1, 2), 0.5);
  assert_eq!(TemporalJitter::halton(2, 2), 0.25);
  assert_eq!(TemporalJitter::halton(3, 2), 0.75);
  assert!((TemporalJitter::halton(1, 3) - 1.0 / 3.0).abs() < 1e-6);
  assert!((TemporalJitter::halton(2, 3) - 2.0 / 3.0).abs() < 1e-6);
}

// Eight places a cycle, each within half a pixel of the centre, none repeated.
#[test]
fn jitter_cycles_through_eight_places_within_the_pixel() {
  let mut jitter: TemporalJitter = TemporalJitter::default();
  let places: Vec<Vec2> = (0..8).map(|_| jitter.next(1.0)).collect();

  assert!(places.iter().all(|it| it.abs().max_element() < 0.5));
  assert_eq!(jitter.next(1.0), places[0]);

  for (index, place) in places.iter().enumerate() {
    assert!(places[index + 1..].iter().all(|other| other != place));
  }
}

// Upscaled twice across, a pixel's samples cycle through four times the places, so each output pixel still gets eight.
#[test]
fn jitter_cycles_through_more_places_the_more_a_frame_is_upscaled() {
  let mut jitter: TemporalJitter = TemporalJitter::default();
  let first: Vec2 = jitter.next(2.0);

  assert!((1..32).all(|_| jitter.next(2.0) != first));
  assert_eq!(jitter.next(2.0), first);
}

// The prepared view is unjittered and NGX takes the jitter apart, in FSR's sense (a drawn texel `m` stands at
// `m + 0.5 - jitter`): its camera puts each point where the drawn frame's jitter, taken out once, says it stands.
#[test]
fn ray_reconstruction_places_hits_through_the_drawn_camera_less_its_jitter() {
  let view: CameraView = CameraView::new(Vec3::ZERO, Mat4::IDENTITY, 60.0, 2.0, 0.1, 100.0);
  let size: Vec2 = Vec2::new(800.0, 400.0);
  let offset: Vec2 = Vec2::new(0.25, -0.5);
  let drawn: CameraView = view.jittered(offset, size);
  let jitter: Vec2 = -offset;
  let (world_to_view, view_to_clip): (Mat4, Mat4) = ResolveFeature::get_ray_camera(&view);
  let to_pixel = |clip: Vec4| Vec2::new(clip.x / clip.w + 1.0, 1.0 - clip.y / clip.w) * size / 2.0;

  for depth in [1.0, 10.0, 90.0] {
    let point: Vec4 = Vec4::new(3.0, 1.0, -depth, 1.0);
    let placed: Vec2 = to_pixel(view_to_clip * world_to_view * point);
    let stood: Vec2 = to_pixel(drawn.get_view_projection() * point) - jitter;

    assert!((placed - stood).abs().max_element() < 1e-3, "{placed} {stood}");
  }
}

// FSR and DLSS read textures at AMD's `log2(render / display) - 1`, TAA at the size lost alone, nothing else biased.
#[test]
fn reads_textures_sharper_by_what_the_upscale_loses() {
  let fsr: f32 = ResolveFeature::get_bias(Some(RenderAntialiasing::Fsr), 1.5);

  assert!((fsr - (1.5f32.recip().log2() - 1.0)).abs() < 1e-6);
  assert_eq!(ResolveFeature::get_bias(Some(RenderAntialiasing::Dlss), 2.0), -2.0);
  assert_eq!(ResolveFeature::get_bias(Some(RenderAntialiasing::Taa), 2.0), -1.0);
  assert_eq!(ResolveFeature::get_bias(Some(RenderAntialiasing::Taa), 1.0), 0.0);
  assert_eq!(ResolveFeature::get_bias(Some(RenderAntialiasing::Fsr), 1.0), -1.0);
  assert_eq!(ResolveFeature::get_bias(None, 2.0), 0.0);
}

#[test]
fn declares_the_rescaled_frame_only_where_a_frame_writes_it() {
  let (viewport, smaller): ((u32, u32), (u32, u32)) = ((1920, 1080), (1280, 720));

  assert!(ResolveFeature::is_upscale_written(
    Some(UpscaleStage::Easu),
    false,
    smaller,
    viewport
  ));
  assert!(ResolveFeature::is_upscale_written(
    Some(UpscaleStage::Downsample),
    false,
    (3840, 2160),
    viewport
  ));
  assert!(ResolveFeature::is_upscale_written(None, true, smaller, viewport));
  // DLSS or FSR upscaling into the viewport's size, or a temporal resolve at it.
  assert!(!ResolveFeature::is_upscale_written(None, false, smaller, viewport));
  assert!(!ResolveFeature::is_upscale_written(None, false, viewport, viewport));
  assert!(!ResolveFeature::is_upscale_written(None, true, viewport, viewport));
}

// A reference's samples stand at their own places of the sequence, unresolved, read as sharp as DLSS reads them, the
// screen-space effects' noise turned by the sample, so every instant averages the same turns.
#[test]
fn a_reference_sample_is_drawn_unresolved_at_its_place_of_the_jitter() {
  let mut options: RenderViewOptions = RenderViewOptions::default();
  let mut resolve: ResolveFeature = ResolveFeature::default();

  options.features.antialiasing = RenderAntialiasing::Taa;
  resolve.set_reference(Some((5, 64)));

  assert_eq!(resolve.next_jitter(&options, 2.0, None), TemporalJitter::at(5));
  assert_eq!(resolve.get_temporal(), None);
  assert_eq!(resolve.get_texture_bias(), -1.0);
  assert_eq!(resolve.get_reference_sample(), Some(5));
  assert_eq!(resolve.get_noise_frame(), 5);

  resolve.set_reference(Some((2, 64)));
  resolve.next_jitter(&options, 2.0, None);

  assert_eq!(resolve.get_noise_frame(), 2);

  resolve.set_reference(None);

  assert_eq!(resolve.get_reference_sample(), None);

  assert_eq!(resolve.get_temporal(), None);
  assert_ne!(resolve.next_jitter(&options, 1.0, None), TemporalJitter::at(5));
  assert_eq!(resolve.get_temporal(), Some(RenderAntialiasing::Taa));
}

// A restarted resolve's jitter starts its sequence again, so two runs from a restart sample alike.
#[test]
fn a_restarted_resolve_jitters_from_the_first_place_again() {
  let mut options: RenderViewOptions = RenderViewOptions::default();
  let mut resolve: ResolveFeature = ResolveFeature::default();

  options.features.antialiasing = RenderAntialiasing::Taa;

  let first: Vec<Vec2> = (0..3).map(|_| resolve.next_jitter(&options, 1.0, None)).collect();

  resolve.restart(ViewRestart::Motion);

  let again: Vec<Vec2> = (0..3).map(|_| resolve.next_jitter(&options, 1.0, None)).collect();

  assert_eq!(first, again);
  assert_eq!(resolve.get_noise_frame(), 0);
}

// A camera that walks or turns a little a frame keeps its history; one that jumps further than a frame's travel or
// turns past a third of a turn cut away, and the next frame's camera is measured from where it landed.
#[test]
fn a_jump_or_a_sharp_turn_is_a_cut() {
  let mut resolve: ResolveFeature = ResolveFeature::default();
  let at = |position: Vec3, yaw: f32| {
    CameraView::new(
      position,
      Mat4::from_rotation_y(-yaw) * Mat4::from_translation(-position),
      60.0,
      1.0,
      0.1,
      100.0,
    )
  };

  assert!(!resolve.is_cut(&at(Vec3::ZERO, 0.0)));
  assert!(!resolve.is_cut(&at(Vec3::new(0.5, 0.0, 0.0), 0.2)));
  assert!(resolve.is_cut(&at(Vec3::new(40.0, 0.0, 0.0), 0.2)));
  assert!(!resolve.is_cut(&at(Vec3::new(40.5, 0.0, 0.0), 0.3)));
  assert!(resolve.is_cut(&at(Vec3::new(40.5, 0.0, 0.0), 2.0)));

  resolve.restart(ViewRestart::Motion);

  assert!(!resolve.is_cut(&at(Vec3::new(-100.0, 0.0, 0.0), 0.0)));
}

// The frame's motion is measured from the last frame's cameras, but across a cut from its own, so a teleport smears
// nothing; the frame after it is measured from where the camera landed.
#[test]
fn nothing_moves_across_a_cut() {
  let mut resolve: ResolveFeature = ResolveFeature::default();
  let at = |x: f32| {
    CameraView::new(
      Vec3::new(x, 0.0, 0.0),
      Mat4::from_translation(Vec3::new(-x, 0.0, 0.0)),
      60.0,
      1.0,
      0.1,
      100.0,
    )
  };
  let jittered = |view: &CameraView| Mat4::from_translation(Vec3::new(0.001, 0.0, 0.0)) * view.get_view_projection();
  let (start, step, landed, after): (CameraView, CameraView, CameraView, CameraView) =
    (at(0.0), at(0.5), at(40.0), at(40.5));

  resolve.next_motion(&start, jittered(&start), CameraJumps::default());

  let moved = resolve.next_motion(&step, jittered(&step), CameraJumps::default());

  assert_eq!(moved.previous, start.get_view_projection());
  assert_eq!(moved.jittered_previous, jittered(&start));

  let cut = resolve.next_motion(&landed, jittered(&landed), CameraJumps::default());

  assert_eq!(cut.previous, cut.current);
  assert_eq!(cut.jittered_previous, jittered(&landed));

  let next = resolve.next_motion(&after, jittered(&after), CameraJumps::default());

  assert_eq!(next.previous, landed.get_view_projection());
}

// A jump its camera declares moves nothing either, however short: a snap keeps the histories, and a cut drops them as
// a guessed one does; a frame with no new jump is measured from the last frame's cameras.
#[test]
fn nothing_moves_across_a_declared_jump_and_only_a_cut_drops_the_histories() {
  let mut resolve: ResolveFeature = ResolveFeature::default();
  let at = |x: f32| {
    CameraView::new(
      Vec3::new(x, 0.0, 0.0),
      Mat4::from_translation(Vec3::new(-x, 0.0, 0.0)),
      60.0,
      1.0,
      0.1,
      100.0,
    )
  };
  let jittered = |view: &CameraView| Mat4::from_translation(Vec3::new(0.001, 0.0, 0.0)) * view.get_view_projection();
  let mut jumps: CameraJumps = CameraJumps::default();

  resolve.next_motion(&at(0.0), jittered(&at(0.0)), jumps);
  jumps.count(CameraJump::Snap);

  let snapped = resolve.next_motion(&at(2.0), jittered(&at(2.0)), jumps);

  assert_eq!(snapped.previous, snapped.current);
  assert!(!resolve.is_camera_cut(), "a snap keeps the histories");

  let moved = resolve.next_motion(&at(2.5), jittered(&at(2.5)), jumps);

  assert_eq!(moved.previous, at(2.0).get_view_projection());

  jumps.count(CameraJump::Cut);

  let cut = resolve.next_motion(&at(3.0), jittered(&at(3.0)), jumps);

  assert_eq!(cut.previous, cut.current);
  assert!(resolve.is_camera_cut(), "a declared cut under the guess's distance");
}

// A camera whose driver declares all its jumps is never guessed to cut: a flick past a third of a turn, or a flight
// past a frame's travel, keeps every history and is measured as the move it is. One that declares none is guessed.
#[test]
fn a_declaring_cameras_flick_or_fast_move_keeps_its_histories() {
  let at = |x: f32, yaw: f32| {
    let position: Vec3 = Vec3::new(x, 0.0, 0.0);

    CameraView::new(
      position,
      Mat4::from_rotation_y(-yaw) * Mat4::from_translation(-position),
      60.0,
      1.0,
      0.1,
      100.0,
    )
  };
  let jittered = |view: &CameraView| Mat4::from_translation(Vec3::new(0.001, 0.0, 0.0)) * view.get_view_projection();
  let declaring: CameraJumps = CameraJumps {
    is_complete: true,
    ..CameraJumps::default()
  };

  for (jumps, is_cut) in [(declaring, false), (CameraJumps::default(), true)] {
    let mut resolve: ResolveFeature = ResolveFeature::default();

    resolve.next_motion(&at(0.0, 0.0), jittered(&at(0.0, 0.0)), jumps);

    let flicked = resolve.next_motion(&at(0.0, 2.0), jittered(&at(0.0, 2.0)), jumps);

    assert_eq!(resolve.is_camera_cut(), is_cut, "a flick");
    assert_eq!(flicked.previous == flicked.current, is_cut);

    resolve.next_motion(&at(40.0, 2.0), jittered(&at(40.0, 2.0)), jumps);
    assert_eq!(resolve.is_camera_cut(), is_cut, "a fast flight");
  }
}

// A history kept at the last frame's pre-exposure is brought to this one's: twice the scale, twice the history; one
// where the scale is unknown, and for the engine's light, which is written as it is.
#[test]
fn the_resolves_carry_their_history_to_this_frames_pre_exposure() {
  let adapting: PreExposure = PreExposure {
    current: 2.0,
    previous: 1.0,
  };
  let unknown: PreExposure = PreExposure {
    current: 1.0,
    previous: 0.0,
  };

  assert_eq!(adapting.get_history_scale(), 2.0);
  assert_eq!(unknown.get_history_scale(), 1.0);
  assert_eq!(PreExposure::NONE.get_history_scale(), 1.0);
  assert_eq!(
    TemporalUniform::new(TemporalFrame {
      current: Mat4::IDENTITY,
      previous: Mat4::IDENTITY,
      previous_view: Mat4::IDENTITY,
      jitter: Vec2::ZERO,
      is_history_valid: true,
      history_scale: 2.0,
    })
    .exposure
    .x,
    2.0
  );

  let view: CameraView = CameraView::new(Vec3::ZERO, Mat4::IDENTITY, 60.0, 1.0, 0.1, 100.0);
  let fsr: FsrUniform = FsrUniform::new(
    FsrDispatch {
      render: (64, 64),
      display: (64, 64),
      phases: 8,
      frame_index: 1,
      ..FsrDispatch::default()
    },
    &view,
  );

  assert_eq!(fsr.delta_pre_exposure, 1.0);
  assert_eq!(fsr.with_delta_pre_exposure(0.5).delta_pre_exposure, 0.5);
}

// A cut is never lost to a frame not drawn: one declared while the view drew nothing is drawn as a cut by the next
// frame prepared, and one whose frame was abandoned by the frame after, until a frame drawing it is submitted.
#[test]
fn draws_as_a_cut_the_next_frame_after_a_cut_skipped_or_abandoned() {
  let mut resolve: ResolveFeature = ResolveFeature::default();
  let view: CameraView = CameraView::new(Vec3::ZERO, Mat4::IDENTITY, 60.0, 1.0, 0.1, 100.0);
  let jittered: Mat4 = view.get_view_projection();
  let mut jumps: CameraJumps = CameraJumps {
    is_complete: true,
    ..CameraJumps::default()
  };
  let submit = |resolve: &mut ResolveFeature| resolve.end_frame(&mut ViewFrameEnd { depth: None });

  resolve.next_motion(&view, jittered, jumps);
  submit(&mut resolve);

  // Two cuts declared while the window was hidden, no frame prepared for either.
  jumps.count(CameraJump::Cut);
  jumps.count(CameraJump::Cut);
  resolve.next_motion(&view, jittered, jumps);

  assert!(resolve.is_camera_cut(), "the first frame drawn after a hidden cut");

  resolve.abandon_frame();
  resolve.next_motion(&view, jittered, jumps);

  assert!(resolve.is_camera_cut(), "the frame after an abandoned cut frame");

  submit(&mut resolve);
  resolve.next_motion(&view, jittered, jumps);

  assert!(!resolve.is_camera_cut(), "once a cut frame was submitted");
}
