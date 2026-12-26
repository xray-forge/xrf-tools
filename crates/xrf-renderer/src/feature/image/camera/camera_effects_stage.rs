/// Stages of the camera effects, one per pipeline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CameraEffectsStage {
  /// Distance and motion of each shown pixel, read from the drawn frame.
  Inputs,
  /// Longest motion in each block of eight pixels.
  MotionReduce,
  /// Longest motion in each tile, from the blocks.
  MotionTiles,
  /// Longest motion in each tile and its neighbours.
  MotionNeighbours,
  /// Frame blurred along its motion.
  MotionBlur,
  /// Frame at half size, with each texel's circle of confusion.
  FocusReduce,
  /// Smallest and largest circle in each tile.
  FocusTiles,
  /// Tile circles spread over the tiles they reach.
  FocusDilate,
  /// Half-size frame gathered over its circles, near and far.
  FocusGather,
  /// Gathered frame blended over the sharp one by each pixel's circle.
  FocusCombine,
  /// Chromatic aberration and vignette of the lens.
  Lens,
}

impl CameraEffectsStage {
  pub(crate) const ALL: [Self; 11] = [
    Self::Inputs,
    Self::MotionReduce,
    Self::MotionTiles,
    Self::MotionNeighbours,
    Self::MotionBlur,
    Self::FocusReduce,
    Self::FocusTiles,
    Self::FocusDilate,
    Self::FocusGather,
    Self::FocusCombine,
    Self::Lens,
  ];
  pub(crate) const COUNT: usize = Self::ALL.len();

  /// Returns the stage's index, which is also its pipeline's.
  pub(crate) const fn get_index(self) -> usize {
    self as usize
  }

  /// Returns the stage's pass name in the frame graph.
  pub(crate) const fn get_pass(self) -> &'static str {
    match self {
      Self::Inputs => "camera inputs",
      Self::MotionReduce => "camera motion reduce",
      Self::MotionTiles => "camera motion tiles",
      Self::MotionNeighbours => "camera motion neighbours",
      Self::MotionBlur => "camera motion blur",
      Self::FocusReduce => "camera focus reduce",
      Self::FocusTiles => "camera focus tiles",
      Self::FocusDilate => "camera focus dilate",
      Self::FocusGather => "camera focus gather",
      Self::FocusCombine => "camera focus combine",
      Self::Lens => "camera lens",
    }
  }

  /// Returns the stage's fragment entry point in `frame/camera_effects`.
  pub(crate) const fn get_fragment(self) -> &'static str {
    match self {
      Self::Inputs => "fs_inputs",
      Self::MotionReduce => "fs_motion_reduce",
      Self::MotionTiles => "fs_motion_tiles",
      Self::MotionNeighbours => "fs_motion_neighbours",
      Self::MotionBlur => "fs_motion_blur",
      Self::FocusReduce => "fs_focus_reduce",
      Self::FocusTiles => "fs_focus_tiles",
      Self::FocusDilate => "fs_focus_dilate",
      Self::FocusGather => "fs_focus_gather",
      Self::FocusCombine => "fs_focus_combine",
      Self::Lens => "fs_lens",
    }
  }
}
