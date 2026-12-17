use xrf_material::XraySurfaceDraw;

/// The blend equation a particle effect composites its sprite with, one pipeline each (`CBlender_Particle`), and a
/// thunderbolt its model and glows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ParticleBlend {
  /// Written over what is behind it.
  Opaque,
  /// `SET`: cut out at its reference and written over.
  CutOut,
  /// `BLEND`: source alpha over its inverse.
  Blend,
  /// `ADD`: added.
  Add,
  /// `ALPHA-ADD`: added, weighed by its alpha.
  AlphaAdd,
  /// `MUL`: multiplied by what is behind it.
  Multiply,
  /// `MUL_2X`: multiplied both ways.
  MultiplyDoubled,
}

impl ParticleBlend {
  /// Every equation, in the order the pass keeps their pipelines.
  pub(crate) const ALL: [Self; 7] = [
    Self::Opaque,
    Self::CutOut,
    Self::Blend,
    Self::Add,
    Self::AlphaAdd,
    Self::Multiply,
    Self::MultiplyDoubled,
  ];

  /// The equation a surface draws its colour with, none for one drawing no colour of its own: an `l_special` alone, or
  /// water no sprite is.
  pub(crate) fn of(draw: XraySurfaceDraw) -> Option<Self> {
    match draw {
      XraySurfaceDraw::Opaque => Some(Self::Opaque),
      XraySurfaceDraw::AlphaTested { .. } => Some(Self::CutOut),
      XraySurfaceDraw::Blended { .. } => Some(Self::Blend),
      XraySurfaceDraw::Added { is_weighted, .. } => Some(if is_weighted { Self::AlphaAdd } else { Self::Add }),
      XraySurfaceDraw::Multiplied { is_doubled } => Some(if is_doubled {
        Self::MultiplyDoubled
      } else {
        Self::Multiply
      }),
      XraySurfaceDraw::Invisible | XraySurfaceDraw::Water { .. } => None,
    }
  }

  /// Its pipeline's index among [`Self::ALL`].
  pub(crate) fn get_index(self) -> usize {
    self as usize
  }

  /// Whether its source is a factor the scene is multiplied by, which is left as drawn rather than taken into the
  /// scene's light as a colour is.
  pub(crate) fn is_multiplied(self) -> bool {
    matches!(self, Self::Multiply | Self::MultiplyDoubled)
  }

  /// Whether it lays its source over what is behind it rather than adding to it or multiplying it: a sprite doing so is
  /// matter, which shows the light that falls on it, where an added one is light and a multiplied one a factor.
  pub(crate) fn is_covering(self) -> bool {
    matches!(self, Self::Opaque | Self::CutOut | Self::Blend)
  }

  /// The colour equation over the scene; the scene's alpha is left as it is.
  pub(crate) fn get_blend_state(self) -> wgpu::BlendState {
    wgpu::BlendState {
      color: self.get_component(),
      alpha: Self::compose_component(wgpu::BlendFactor::Zero, wgpu::BlendFactor::One),
    }
  }

  /// The equation by its source and destination factors, added.
  pub(crate) fn get_component(self) -> wgpu::BlendComponent {
    match self {
      Self::Opaque | Self::CutOut => Self::compose_component(wgpu::BlendFactor::One, wgpu::BlendFactor::Zero),
      Self::Blend => Self::compose_component(wgpu::BlendFactor::SrcAlpha, wgpu::BlendFactor::OneMinusSrcAlpha),
      Self::Add => Self::compose_component(wgpu::BlendFactor::One, wgpu::BlendFactor::One),
      Self::AlphaAdd => Self::compose_component(wgpu::BlendFactor::SrcAlpha, wgpu::BlendFactor::One),
      Self::Multiply => Self::compose_component(wgpu::BlendFactor::Dst, wgpu::BlendFactor::Zero),
      Self::MultiplyDoubled => Self::compose_component(wgpu::BlendFactor::Dst, wgpu::BlendFactor::Src),
    }
  }

  fn compose_component(src_factor: wgpu::BlendFactor, dst_factor: wgpu::BlendFactor) -> wgpu::BlendComponent {
    wgpu::BlendComponent {
      src_factor,
      dst_factor,
      operation: wgpu::BlendOperation::Add,
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_material::XraySurfaceDraw;

  use super::ParticleBlend;

  #[test]
  fn takes_each_draw_to_its_equation_and_none_for_no_colour() {
    assert_eq!(
      ParticleBlend::of(XraySurfaceDraw::Added {
        is_weighted: true,
        reference: 0
      }),
      Some(ParticleBlend::AlphaAdd)
    );
    assert_eq!(
      ParticleBlend::of(XraySurfaceDraw::Blended { reference: 0 }),
      Some(ParticleBlend::Blend)
    );
    assert_eq!(ParticleBlend::of(XraySurfaceDraw::Invisible), None);

    for (index, blend) in ParticleBlend::ALL.iter().enumerate() {
      assert_eq!(blend.get_index(), index);
    }
  }

  // Matter is what hides the scene behind it; light adds to it, and a factor is neither.
  #[test]
  fn covers_the_scene_unless_it_adds_to_it_or_multiplies_it() {
    let covering: Vec<ParticleBlend> = ParticleBlend::ALL
      .into_iter()
      .filter(|blend| blend.is_covering())
      .collect();

    assert_eq!(
      covering,
      [ParticleBlend::Opaque, ParticleBlend::CutOut, ParticleBlend::Blend]
    );
    assert!(covering.iter().all(|blend| !blend.is_multiplied()));
  }
}
