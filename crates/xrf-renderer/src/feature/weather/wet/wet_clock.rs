use crate::scene::level::view_time::ViewTime;

/// Clocks of the wet surfaces this frame: the seconds of the splashes, flow and ripples (the falling rain's clock, or
/// the level's without rain), and the view's time, by which the drift advances.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WetClock {
  pub splashes: f64,
  pub view: ViewTime,
}
