use xrf_math::glam::{Mat4, Vec2, Vec3};
use xrf_renderer_contract::CameraView;

use crate::feature::lighting::shadows::cascades::cascade_stray::CascadeStray;
use crate::feature::lighting::shadows::level_shadows::{RENEW_AHEAD, SWEEP_SLICES};
use crate::feature::scene::statics::statics_feature::RECEIVER_WIDEN;

/// Metres the camera may move from the view its trees were kept for, before those near its sides may miss shadows.
const MOVE_MOST: f32 = 4.0;

/// Degrees a camera of parallel rays may turn, since its view has no angle to widen.
const PARALLEL_TURN_MOST: f32 = 10.0;

/// Views a cascade's trees were last drawn for, when only those whose shadows fall near the camera's view were drawn.
///
/// Past the widening they were drawn with (`RECEIVER_WIDEN`), the ground the camera turns to has no tree shadows yet. A
/// sway sweep draws the map over several frames, so each run of rows has its own camera.
#[derive(Clone, Debug)]
pub(crate) struct ReceivedViews {
  runs: Vec<ReceivedRun>,
  stray: CascadeStray,
}

impl ReceivedViews {
  /// Creates the views for a whole map drawn for `camera`.
  pub(crate) fn new(camera: &CameraView) -> Self {
    Self {
      runs: vec![ReceivedRun {
        camera: *camera,
        first: 0,
        last: SWEEP_SLICES,
      }],
      stray: CascadeStray::default(),
    }
  }

  /// Records that a sweep drew slices `first` to before `last` for `camera`, replacing what they held.
  pub(crate) fn note_swept(&mut self, camera: &CameraView, (first, last): (u32, u32)) {
    // A sweep draws its slices in order, so a run before `first` is its own and any later one is from an earlier draw.
    for run in self.runs.iter_mut().filter(|run| run.last > first) {
      run.first = run.first.max(last);
    }

    self.runs.retain(|run| run.first < run.last);
    self.runs.push(ReceivedRun {
      camera: *camera,
      first,
      last,
    });
  }

  /// Follows the `camera` once a frame and returns the frames until it leaves the views its trees were kept for, when
  /// that is within `RENEW_AHEAD`; zero once it has left them.
  pub(crate) fn follow(&mut self, camera: &CameraView) -> Option<u32> {
    let share: f32 = self.runs.iter().map(|run| run.get_left(camera)).fold(0.0, f32::max);
    let held_for: Option<u32> = self.stray.follow(share);

    if share > 1.0 {
      Some(0)
    } else {
      held_for.filter(|frames| *frames <= RENEW_AHEAD)
    }
  }
}

/// Run of a map's slices, `first` to before `last`, and the camera its trees were drawn for.
#[derive(Clone, Copy, Debug)]
struct ReceivedRun {
  camera: CameraView,
  first: u32,
  last: u32,
}

impl ReceivedRun {
  /// Returns the share of its margin the `camera` used up by turning and moving; one where it leaves it.
  fn get_left(&self, camera: &CameraView) -> f32 {
    self.get_turned(camera) + self.camera.position.distance(camera.position) / MOVE_MOST
  }

  /// Returns the share of the widening the `camera` used up by its turn and its lens, one at the widened view's sides.
  ///
  /// It measures the corner of the camera's view that went farthest past this view's sides.
  fn get_turned(&self, camera: &CameraView) -> f32 {
    if self.camera.is_orthographic() || camera.is_orthographic() {
      let turned: f32 = self.camera.get_look().angle_between(camera.get_look());

      return turned / PARALLEL_TURN_MOST.to_radians();
    }

    let tangents: Vec2 = self.camera.get_lens_tangents();
    let half: Vec2 = tangents.map(f32::atan);
    let spare: Vec2 = (tangents / RECEIVER_WIDEN).map(f32::atan) - half;
    let turn: Mat4 = self.camera.view * camera.view.inverse();
    let lens: Vec2 = camera.get_lens_tangents();

    [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
      .into_iter()
      .map(|(x, y)| {
        let corner: Vec3 = turn.transform_vector3(Vec3::new(x * lens.x, y * lens.y, -1.0));
        let stood: Vec2 = Vec2::new(corner.x.abs().atan2(-corner.z), corner.y.abs().atan2(-corner.z));

        ((stood - half) / spare).max_element()
      })
      .fold(0.0, f32::max)
  }
}
