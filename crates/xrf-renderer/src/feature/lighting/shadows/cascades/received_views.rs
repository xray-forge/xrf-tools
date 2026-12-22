use xrf_math::glam::{Mat4, Vec2, Vec3};
use xrf_renderer_contract::CameraView;

use crate::feature::lighting::shadows::cascades::cascade_stray::CascadeStray;
use crate::feature::lighting::shadows::level_shadows::{RENEW_AHEAD, SWEEP_SLICES};
use crate::feature::scene::statics::statics_feature::RECEIVER_WIDEN;

/// Metres the camera may move from where its trees were kept for, before those near its view's sides may miss shadows.
const MOVE_MOST: f32 = 4.0;

/// Degrees a camera of parallel rays, whose view has no angle to widen, may turn.
const PARALLEL_TURN_MOST: f32 = 10.0;

/// The views a cascade's trees were last drawn for, where only those whose shadows fall about the camera's were drawn:
/// past the widening they were drawn with (`RECEIVER_WIDEN`), the ground the camera turns to has no trees' shadows yet.
/// A sweep of the trees' sway draws the map's rows over several frames, each run of them for the camera then.
#[derive(Clone, Debug)]
pub(crate) struct ReceivedViews {
  runs: Vec<ReceivedRun>,
  stray: CascadeStray,
}

impl ReceivedViews {
  /// The whole map's trees drawn for `camera`.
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

  /// Notes a sweep's slices `first` to before `last` drawn for `camera`, over what they held.
  pub(crate) fn note_swept(&mut self, camera: &CameraView, (first, last): (u32, u32)) {
    // A sweep draws its slices in order, so a run before `first` is its own and any from there on an earlier draw's.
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

  /// Follows how far the `camera` went from the view it left farthest, once a frame, and answers in how many frames it
  /// leaves what the trees were kept for where that is within `RENEW_AHEAD`: none left once it did.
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

/// A run of a map's slices, `first` to before `last`, and the camera its trees were drawn for.
#[derive(Clone, Copy, Debug)]
struct ReceivedRun {
  camera: CameraView,
  first: u32,
  last: u32,
}

impl ReceivedRun {
  /// The share of what its trees were kept wider by that the `camera` used up, one where it leaves them.
  fn get_left(&self, camera: &CameraView) -> f32 {
    self.get_turned(camera) + self.camera.position.distance(camera.position) / MOVE_MOST
  }

  /// The share of the widening the `camera` used up by its turn and its lens: how far past this view's sides the corner
  /// of its own that went farthest stands, one where it reaches the widened view's.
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
