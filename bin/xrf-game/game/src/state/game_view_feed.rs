use std::sync::Arc;
use std::time::Instant;

use xrf_game_loop::{LoopFeed, LoopRead};
use xrf_game_movement::MovementCamera;
use xrf_world::{WorldFedCamera, WorldFedClock, WorldFedView, WorldViewFeed};

use crate::state::game_frame::GameFrame;
use crate::view::game_viewpoint::GameViewpoint;

/// The game loop's frames as the world draws them, read at each render frame's start. The camera is whatever the view
/// follows (`GameViewpoint`): the actor's own view does not wait a tick, facing where presentation's look faces now and
/// standing where the latest tick left it, carried forward to the frame's instant by how fast it moved; a free camera
/// stands where its flight reaches by the frame's instant. The game's day, which the viewport's weather follows, and
/// what else the frame draws blend one tick behind. While the loop stands still, the actor's view is the latest tick's,
/// carried nowhere, and the day holds at it, running at no rate; a free camera flies on.
pub struct GameViewFeed {
  feed: Arc<LoopFeed<GameFrame>>,
  viewpoint: Arc<GameViewpoint>,
  /// The lens the camera is drawn through; its pose is replaced each frame.
  lens: WorldFedCamera,
}

impl GameViewFeed {
  pub fn new(feed: Arc<LoopFeed<GameFrame>>, viewpoint: Arc<GameViewpoint>, lens: WorldFedCamera) -> Self {
    Self { feed, viewpoint, lens }
  }

  /// The camera the view is drawn through at `now`, as the viewpoint follows it.
  pub fn get_camera(&self, read: &LoopRead<GameFrame>, now: Instant) -> MovementCamera {
    self.viewpoint.get_camera(&self.feed, read, now)
  }

  /// The day as the world follows it at `read`: blended a tick behind and running at the latest tick's factor, or held
  /// at the latest tick at no rate where the loop stands still.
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
  /// Before the loop's first frame, the lens camera as given and the viewport's own clock.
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
