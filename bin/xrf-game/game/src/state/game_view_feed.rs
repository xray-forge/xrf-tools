use std::sync::Arc;
use std::time::Instant;

use xrf_game_loop::{LoopFeed, LoopRead};
use xrf_game_movement::MovementCamera;
use xrf_world::{WorldFedCamera, WorldFedClock, WorldFedView, WorldViewFeed};

use crate::state::game_frame::GameFrame;
use crate::view::game_viewpoint::GameViewpoint;

/// Game loop frames as the world draws them, read at each render frame start. The camera follows `GameViewpoint`: the
/// actor view faces the current look without delay and is interpolated a tick behind, while a free camera is where its
/// flight is at the frame instant. The day and other drawn state also blend a tick behind; while the loop stands still
/// the actor view and day hold at the latest tick, and a free camera flies on.
pub struct GameViewFeed {
  feed: Arc<LoopFeed<GameFrame>>,
  viewpoint: Arc<GameViewpoint>,
  /// Camera lens, whose pose is replaced each frame.
  lens: WorldFedCamera,
}

impl GameViewFeed {
  pub fn new(feed: Arc<LoopFeed<GameFrame>>, viewpoint: Arc<GameViewpoint>, lens: WorldFedCamera) -> Self {
    Self { feed, viewpoint, lens }
  }

  /// Returns the view camera at `now` by the viewpoint follow target.
  pub fn get_camera(&self, read: &LoopRead<GameFrame>, now: Instant) -> MovementCamera {
    self.viewpoint.get_camera(&self.feed, read, now)
  }

  /// Returns the world day at `read`: blended a tick behind at the latest factor, or held at the latest tick at zero
  /// rate while the loop stands still.
  pub fn get_clock(&self, read: &LoopRead<GameFrame>) -> WorldFedClock {
    if self.feed.is_paused() {
      return WorldFedClock {
        time: read.latest.state.time_of_day,
        rate: 0.0,
      };
    }

    WorldFedClock {
      time: read.previous.state.blend_time_of_day(&read.latest.state, read.alpha),
      rate: read.latest.state.time_factor,
    }
  }
}

impl WorldViewFeed for GameViewFeed {
  /// Uses the given lens camera and the viewport clock before the first loop frame.
  fn read(&self, now: Instant) -> WorldFedView {
    let Some(read): Option<LoopRead<GameFrame>> = self.feed.read(now) else {
      return WorldFedView {
        camera: self.lens,
        clock: None,
      };
    };
    let camera: MovementCamera = self.get_camera(&read, now);

    WorldFedView {
      camera: WorldFedCamera {
        position: camera.position,
        forward: camera.get_forward(),
        up: camera.get_up(),
        ..self.lens
      },
      clock: Some(self.get_clock(&read)),
    }
  }
}
