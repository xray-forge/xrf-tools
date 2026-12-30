use std::ops::ControlFlow;

use xrf_geometry::{Facing, Ray, TraceHit, Tracer};

use crate::ray::ray_alpha::RayAlpha;
use crate::ray::ray_transmission::RayTransmission;

/// Rules of a shadow ray through the ray model, shared by the CPU and the GPU.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RayRules {
  pub(crate) facing: Facing,
  pub(crate) alpha: RayAlpha,
  /// Whether a ray skips its point's own face; read by the GPU only, as the CPU's lighters skip it through their
  /// opacity.
  pub(crate) is_skipping: bool,
  /// Whether a face counts only when the CPU's test (`Triangle::cross`) meets it too; read by the GPU only.
  pub(crate) is_cpu_tested: bool,
}

impl RayRules {
  /// Rules of xrDO_Light (`xrDO_Light/LightThread.cpp`).
  ///
  /// A face stops a ray from its front only (`OPT_CULL`), an alpha texel lets `1 - alpha` through, and no face is
  /// skipped.
  pub(crate) const DETAILS: Self = Self {
    facing: Facing::Front,
    alpha: RayAlpha::Linear,
    is_skipping: false,
    is_cpu_tested: false,
  };

  /// Rules of xrAI's cover rays (`xrAI/compiler_cover.cpp`), the same as xrDO_Light's.
  pub(crate) const COVERS: Self = Self::DETAILS;

  /// Rules of xrLC (`xrLC_Light/xrDeflectorLight.cpp`).
  ///
  /// A face stops a ray from either side (`ray_options(0)`), an alpha texel lets `1 - alpha²` through, and a ray skips
  /// its point's own face.
  ///
  /// The GPU also applies the CPU's test: for samples on faces and grazing sky directions its watertight test accepts
  /// crossings the CPU's determinant test rejects, which shifts a lightmap by a step of light.
  pub(crate) const LEVEL: Self = Self {
    facing: Facing::Both,
    alpha: RayAlpha::Squared,
    is_skipping: true,
    is_cpu_tested: true,
  };

  /// Bits of the rules, `RULE_*` in `ray_scene.wgsl`.
  const RULE_BOTH_SIDES: u32 = 1;
  const RULE_SQUARED_ALPHA: u32 = 2;
  const RULE_SKIPPING: u32 = 4;
  const RULE_CPU_TEST: u32 = 8;

  /// Returns the share of a shadow ray that passes a face of `opacity`.
  pub(crate) fn get_transmittance(self, opacity: f32) -> f32 {
    match self.alpha {
      RayAlpha::Linear => 1.0 - opacity,
      RayAlpha::Squared => 1.0 - opacity * opacity,
    }
  }

  /// Traces `ray` through `tracer` by these rules, with `opacity` giving each hit's opacity in 0..1.
  ///
  /// The walk ends at the first fully opaque face. Its transmittance is 0, so later faces cannot change the result.
  pub(crate) fn trace(self, tracer: &impl Tracer, ray: &Ray, opacity: impl Fn(&TraceHit) -> f32) -> RayTransmission {
    let mut transmission: RayTransmission = RayTransmission {
      transmittance: 1.0,
      occluder: None,
    };

    tracer.try_for_each_hit_facing(ray, self.facing, |hit| {
      let stops: f32 = opacity(&hit);

      transmission.transmittance *= self.get_transmittance(stops);

      if stops >= 1.0 {
        transmission.occluder = Some(hit.face);

        return ControlFlow::Break(());
      }

      ControlFlow::Continue(())
    });

    transmission
  }

  /// Returns the rules as the shader's bits.
  pub(crate) fn get_bits(self) -> u32 {
    let mut bits: u32 = 0;

    if self.facing == Facing::Both {
      bits |= Self::RULE_BOTH_SIDES;
    }

    if self.alpha == RayAlpha::Squared {
      bits |= Self::RULE_SQUARED_ALPHA;
    }

    if self.is_skipping {
      bits |= Self::RULE_SKIPPING;
    }

    if self.is_cpu_tested {
      bits |= Self::RULE_CPU_TEST;
    }

    bits
  }
}
