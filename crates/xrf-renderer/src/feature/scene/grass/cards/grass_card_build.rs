use crate::feature::scene::grass::cards::grass_card_layout::GrassCardLayout;

/// Whether the cards are laid out and their structure built anew this frame, or their last layout kept and the
/// structure refit in place, at a tenth of a build's cost (`shaders/grass/cards.wgsl`). A refit moves the triangles of
/// its build and can neither add nor drop one, so the cards are laid out again where another layout stands
/// (`GrassCardLayout`), while the ring still plants what a jump or a replanting staled, and after a frame that stood
/// them untraced or not at all, which builds nothing. The ring plants whether or not the cards stand, so cards that
/// come to stand over a ring planted whole are laid out once.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GrassCardBuild {
  /// The layout of the structure's last build; none while there is none to refit.
  built: Option<GrassCardLayout>,
  /// The layout the ring last planted about; none before it planted.
  planted: Option<GrassCardLayout>,
  /// Frames the ring may still plant slots over, each laid out anew.
  planting_frames: u32,
  is_rebuilt: bool,
}

impl GrassCardBuild {
  /// Follows a frame the ring plants about `layout`, and decides how it stands the cards there, traced where
  /// `is_traced`; `planting_frames` is how many the ring takes at most to plant every one of its slots.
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

  /// Forgets the last build: the cards' structure made again.
  pub(crate) fn forget(&mut self) {
    self.built = None;
  }

  /// Whether this frame lays the cards out and builds their structure anew.
  pub(crate) fn is_rebuilt(&self) -> bool {
    self.is_rebuilt
  }

  /// How this frame builds the cards' structure: anew, or refit in place.
  pub(crate) fn get_update_mode(&self) -> wgpu::AccelerationStructureUpdateMode {
    if self.is_rebuilt {
      wgpu::AccelerationStructureUpdateMode::Build
    } else {
      wgpu::AccelerationStructureUpdateMode::PreferUpdate
    }
  }
}
