use crate::feature::scene::grass::cards::grass_card_layout::GrassCardLayout;

/// Decides whether the cards and their structure are built anew this frame, or their last layout is refit in place at a
/// tenth of the cost (`shaders/grass/cards.wgsl`).
///
/// A refit cannot add or drop triangles. The cards are laid out again when the layout changes (`GrassCardLayout`),
/// while the ring still plants after a jump or a replanting, and after a frame that built no traced cards.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GrassCardBuild {
  /// Layout of the structure's last build, `None` while there is nothing to refit.
  built: Option<GrassCardLayout>,
  /// Layout the ring last planted for, `None` before it planted.
  planted: Option<GrassCardLayout>,
  /// Frames the ring may still take to plant its slots, each of which lays the cards out anew.
  planting_frames: u32,
  is_rebuilt: bool,
}

impl GrassCardBuild {
  /// Follows a frame that plants the ring for `layout` and decides how its cards are built, traced where `is_traced`.
  /// `planting_frames` is the most frames the ring takes to plant every slot.
  pub(crate) fn advance(&mut self, layout: GrassCardLayout, is_traced: bool, planting_frames: u32) {
    let is_planting: bool = self.planting_frames > 0;

    self.planting_frames = if self.planted.is_some_and(|planted| layout.is_step_from(&planted)) {
      self.planting_frames.saturating_sub(1)
    } else {
      planting_frames
    };
    self.planted = Some(layout);
    self.is_rebuilt = !is_traced || is_planting || self.built != Some(layout);
    self.built = is_traced.then_some(layout);
  }

  /// Forgets the last build, when the cards' structure is made again.
  pub(crate) fn forget(&mut self) {
    self.built = None;
  }

  /// Returns whether this frame lays the cards out and builds their structure anew.
  pub(crate) fn is_rebuilt(&self) -> bool {
    self.is_rebuilt
  }

  /// Returns the update mode of the cards' structure this frame: a build or a refit in place.
  pub(crate) fn get_update_mode(&self) -> wgpu::AccelerationStructureUpdateMode {
    if self.is_rebuilt {
      wgpu::AccelerationStructureUpdateMode::Build
    } else {
      wgpu::AccelerationStructureUpdateMode::PreferUpdate
    }
  }
}
