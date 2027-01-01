use xrf_material::MaterialBlend;

/// Blend equation of a particle sprite, one pipeline each; also used by thunderbolts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ParticleBlend {
  /// Replaces the scene.
  Opaque,
  /// Alpha tested against its cutoff, then replaces the scene.
  CutOut,
  /// Alpha blended.
  Blend,
  /// Added.
  Add,
  /// Added, weighted by its alpha.
  AlphaAdd,
  /// Multiplied by the scene.
  Multiply,
  /// Multiplied by the scene and doubled.
  MultiplyDoubled,
}

impl ParticleBlend {
  /// Every equation, in the order of the pass's pipelines.
  pub(crate) const ALL: [Self; 7] = [
    Self::Opaque,
    Self::CutOut,
    Self::Blend,
    Self::Add,
    Self::AlphaAdd,
    Self::Multiply,
    Self::MultiplyDoubled,
  ];

  /// Returns the pipeline's index in [`Self::ALL`].
  pub(crate) fn get_index(self) -> usize {
    self as usize
  }

  /// Returns whether the source is a factor that multiplies the scene, so it must not be converted into light.
  pub(crate) fn is_multiplied(self) -> bool {
    matches!(self, Self::Multiply | Self::MultiplyDoubled)
  }

  /// Returns whether the source covers the scene, so it is lit; an added or multiplied one is not.
  pub(crate) fn is_covering(self) -> bool {
    matches!(self, Self::Opaque | Self::CutOut | Self::Blend)
  }

  /// Returns the blend state over a layer (`DisplayBlendFeature`), whose alpha gathers how much of the scene is
  /// covered. A source that replaces the scene covers all of it, an added one none, and a factor what it takes away. A
  /// scene that is drawn into directly has an alpha of one, which every equation keeps.
  pub(crate) fn get_blend_state(self) -> wgpu::BlendState {
    wgpu::BlendState {
      color: self.get_component(),
      alpha: if self.is_covering() || self.is_multiplied() {
        Self::compose_component(wgpu::BlendFactor::One, wgpu::BlendFactor::OneMinusSrcAlpha)
      } else {
        Self::compose_component(wgpu::BlendFactor::Zero, wgpu::BlendFactor::One)
      },
    }
  }

  /// Returns the additive equation with its source and destination factors.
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

impl From<MaterialBlend> for ParticleBlend {
  fn from(blend: MaterialBlend) -> Self {
    match blend {
      MaterialBlend::Opaque => Self::Opaque,
      MaterialBlend::Masked { .. } => Self::CutOut,
      MaterialBlend::Alpha { .. } => Self::Blend,
      MaterialBlend::Additive { is_weighted: true, .. } => Self::AlphaAdd,
      MaterialBlend::Additive { .. } => Self::Add,
      MaterialBlend::Multiply { is_doubled: true } => Self::MultiplyDoubled,
      MaterialBlend::Multiply { .. } => Self::Multiply,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::ParticleBlend;

  #[test]
  fn lists_every_equation_at_its_own_index() {
    for (index, blend) in ParticleBlend::ALL.iter().enumerate() {
      assert_eq!(blend.get_index(), index);
    }
  }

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
