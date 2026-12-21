use crate::feature::scene::grass::cards::grass_card_layout::GrassCardLayout;

/// Whether the cards are laid out and their structure built anew this frame, or their last layout kept and the
/// structure refit in place, at a tenth of a build's cost (`shaders/grass/cards.wgsl`). A refit moves the triangles of
/// its build and can neither add nor drop one, so the cards are laid out again where another layout stands
/// (`GrassCardLayout`), while the ring still plants what a jump or a replanting staled, and after a frame that stood
/// them untraced or not at all, which builds nothing.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GrassCardBuild {
  /// The layout of the structure's last build; none while there is none to refit.
  built: Option<GrassCardLayout>,
  /// Frames the ring may still plant slots over, each laid out anew.
  planting_frames: u32,
  is_rebuilt: bool,
  /// Flips with each build anew: the structure is refit in place only where a build spans as many triangles as its last
  /// (`wgpu-core`'s `map_blas`), so each build anew spans the room short of its last triangle or whole, unlike the one
  /// before.
  is_short: bool,
}

impl GrassCardBuild {
  /// Decides how this frame stands the cards in `layout`, traced where `is_traced`; `planting_frames` is how many the
  /// ring takes at most to plant every one of its slots.
  pub(crate) fn advance(&mut self, layout: GrassCardLayout, is_traced: bool, planting_frames: u32) {
    if !is_traced {
      self.forget();
      self.is_rebuilt = true;

      return;
    }

    let is_planting: bool = self.planting_frames > 0;

    self.planting_frames = if self.built.is_some_and(|built| layout.is_step_from(&built)) {
      self.planting_frames.saturating_sub(1)
    } else {
      planting_frames
    };
    self.is_rebuilt = is_planting || self.built != Some(layout);
    self.is_short ^= self.is_rebuilt;
    self.built = Some(layout);
  }

  /// Forgets the last build: the cards' structure made again, or its cards not stood for a frame.
  pub(crate) fn forget(&mut self) {
    self.built = None;
  }

  /// Whether this frame lays the cards out and builds their structure anew.
  pub(crate) fn is_rebuilt(&self) -> bool {
    self.is_rebuilt
  }

  /// Triangles of the `capacity` the cards hold that this frame's build spans.
  pub(crate) fn get_built_triangles(&self, capacity: u32) -> u32 {
    capacity - u32::from(self.is_short)
  }
}
