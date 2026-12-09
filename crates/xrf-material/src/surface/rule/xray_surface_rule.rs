use xrf_shaders::{ShaderBlender, ShaderBlenderClass};

use crate::surface::XraySurfaceDraw;
use crate::surface::rule::{XrayParticleBlending, XrayScreenSetBlending, XraySurfaceAlpha, XraySurfaceAlphaReference};

/// The alpha rule a blender class follows: which knobs it reads, and what the deferred renderer compiles from them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum XraySurfaceRule {
  /// `B_MODEL`, what almost every mesh surface names, and the only rule whose reference decides the pass
  /// (`blenders/blender_deffer_model.cpp`).
  Model,
  /// `B_MODEL_EbB` and `B_LmEbB`: the switch alone, and its forward pass tests against nothing
  /// (`blenders/Blender_Model_EbB_deferred.cpp`).
  EnvironmentMapped,
  /// `B_DEFAULT_AREF` and `B_VERT_AREF`: cut out until the switch asks for blending, which is the opposite of what the
  /// same word means to [`Self::Model`] (`blenders/blender_deffer_aref.cpp`).
  LevelAref,
  /// `B_TREE`: the switch is passed straight to `uber_deffer` as its aref flag
  /// (`blenders/Blender_tree_deferred.cpp`).
  Tree,
  /// `B_DETAIL`: always the `_aref` shader variant, whatever the switch says
  /// (`blenders/Blender_detail_still_deferred.cpp`).
  Detail,
  /// `B_PARTICLE`: a blend equation chosen outright by a token, each forward pass testing against zero
  /// (`blenders/Blender_Particle_deferred.cpp`).
  Particle,
  /// `B_SCREEN_SET`: a blend equation chosen outright by a token rather than derived from a switch
  /// (`blenders/Blender_Screen_SET.cpp`). A level reaches it through its decals, its glows and its LOD imposters.
  ScreenSet,
  /// The classes whose compile reads no alpha at all, so their surfaces are opaque however the texture is authored.
  Opaque,
}

impl XraySurfaceRule {
  /// `B_MODEL`'s alpha switch (`blenders/Blender_Model.cpp`).
  const MODEL_SWITCH: &'static str = "Use alpha-channel";
  /// The level and scenery classes' alpha switch (`blenders/blender_deffer_aref.cpp`, `blenders/Blender_tree.cpp`).
  const LEVEL_SWITCH: &'static str = "Alpha-blend";
  /// The environment mapped classes' alpha switch (`blenders/Blender_Model_EbB.cpp`), spelled with a capital B.
  const ENVIRONMENT_SWITCH: &'static str = "Alpha-Blend";
  /// The environment mapped classes' cube, by its marker and name (`blenders/Blender_Model_EbB.cpp`).
  const ENVIRONMENT_MARKER: &'static str = "Environment map";
  const ENVIRONMENT_NAME: &'static str = "Name";
  /// The tree class's switch for an object stored as a tree, `oNotAnTree` (`blenders/Blender_tree.cpp`).
  const OBJECT_LOD: &'static str = "Object LOD";
  /// The particle class's edge addressing switch (`blenders/Blender_Particle.cpp`).
  const TEXTURE_CLAMP: &'static str = "Texture clamp";
  /// The authored reference, for the classes that write one (`blenders/Blender_Model.cpp`).
  const REFERENCE: &'static str = "Alpha ref";

  /// The reference below which an alpha blended model surface leaves the deferred path for a forward pass.
  const FORWARD_REFERENCE_LIMIT: u8 = 16;

  /// What a forward pass tests against for the rules that pass no reference of their own, both `r_Pass(..., TRUE, 0)`
  /// (`blenders/blender_deffer_model.cpp`, `blenders/Blender_Model_EbB_deferred.cpp`).
  const BLENDED_DEFAULT_REFERENCE: u8 = 0;

  /// The `Alpha ref` `B_MODEL`, `B_PARTICLE` and `B_SCREEN_SET` start from, and keep where a file omits it
  /// (`CBlender_deffer_model::CBlender_deffer_model`, `CBlender_Particle`, `CBlender_Screen_SET`).
  const DEFAULT_REFERENCE: u8 = 32;
  /// The `Alpha ref` the level cut-out classes start from (`CBlender_deffer_aref::CBlender_deffer_aref`).
  const LEVEL_DEFAULT_REFERENCE: u8 = 200;
  /// `Texture clamp`, which both classes that write it start switched on.
  const DEFAULT_TEXTURE_CLAMP: bool = true;

  /// The rule a class follows, or `None` for one this crate does not model.
  pub(crate) fn of(class: ShaderBlenderClass) -> Option<Self> {
    match class {
      ShaderBlenderClass::MODEL => Some(Self::Model),
      ShaderBlenderClass::MODEL_EB_B | ShaderBlenderClass::LM_EB_B => Some(Self::EnvironmentMapped),
      ShaderBlenderClass::DEFAULT_AREF | ShaderBlenderClass::VERT_AREF => Some(Self::LevelAref),
      ShaderBlenderClass::TREE => Some(Self::Tree),
      ShaderBlenderClass::DETAIL => Some(Self::Detail),
      ShaderBlenderClass::SCREEN_SET => Some(Self::ScreenSet),
      ShaderBlenderClass::PARTICLE => Some(Self::Particle),
      ShaderBlenderClass::DEFAULT
      | ShaderBlenderClass::VERT
      | ShaderBlenderClass::LM_BMM_D
      | ShaderBlenderClass::BMM_D_OLD => Some(Self::Opaque),
      _ => None,
    }
  }

  /// The knobs this rule reads, by the spellings the class that follows it uses, and the values its class starts from
  /// where a file omits them.
  pub(crate) fn read(self, blender: &ShaderBlender) -> XraySurfaceAlpha {
    XraySurfaceAlpha::read(blender, self.switch(), self.reference())
  }

  /// Whether the class compiles its surface through `uber_deffer`, which is what binds a bump pair and a detail: every
  /// deferred pass does, and the forward pass a blended surface takes instead (`model_def_lq`, `model_env_lq`,
  /// `lmapE`, `vert`) binds its base alone.
  pub(crate) fn is_deferred(draw: XraySurfaceDraw) -> bool {
    !matches!(draw, XraySurfaceDraw::Blended { .. })
  }

  /// The pass the renderer compiles for one blender, which is the knobs this rule reads out of it.
  pub(crate) fn draw(self, blender: &ShaderBlender, alpha: XraySurfaceAlpha) -> XraySurfaceDraw {
    // The classes that name their equation outright by a token. An index no build of them defines leaves the surface
    // drawn as written, which is what the engine's own `switch` does with one.
    match self {
      Self::Particle => blender
        .token(XrayParticleBlending::PROPERTY)
        .and_then(XrayParticleBlending::of)
        .map_or(XraySurfaceDraw::Opaque, XrayParticleBlending::draw),
      Self::ScreenSet => blender
        .token(XrayScreenSetBlending::PROPERTY)
        .and_then(XrayScreenSetBlending::of)
        .map_or(XraySurfaceDraw::Opaque, |blending| {
          blending.draw(alpha.reference.unwrap_or(Self::BLENDED_DEFAULT_REFERENCE))
        }),
      _ => self.compile(alpha),
    }
  }

  /// The pass the deferred renderer compiles for the classes whose alpha is a switch and a reference.
  fn compile(self, alpha: XraySurfaceAlpha) -> XraySurfaceDraw {
    let cut_out: XraySurfaceDraw = XraySurfaceDraw::AlphaTested {
      reference: XraySurfaceDraw::DEFERRED_ALPHA_REFERENCE,
    };
    let blended: XraySurfaceDraw = XraySurfaceDraw::Blended {
      reference: alpha.reference.unwrap_or(Self::BLENDED_DEFAULT_REFERENCE),
    };

    // Matched without a wildcard, so a rule added to `of` cannot reach a viewer as silently opaque.
    match self {
      // Strict sorting takes the surface forward whatever its switch says, and so does a low reference with alpha on;
      // anything else reading alpha is cut out of the g-buffer at the shader's own constant.
      Self::Model if alpha.is_strict_sorting => blended,
      Self::Model if alpha.is_switched_on() => {
        let is_forward: bool = alpha
          .reference
          .is_some_and(|reference| reference < Self::FORWARD_REFERENCE_LIMIT);

        if is_forward { blended } else { cut_out }
      }
      Self::EnvironmentMapped if alpha.is_switched_on() => blended,
      // The switch inverted: off is the cut-out this class exists for, on leaves the deferred path.
      Self::LevelAref => {
        if alpha.is_switched_on() {
          blended
        } else {
          cut_out
        }
      }
      Self::Tree if alpha.is_switched_on() => cut_out,
      // The one rule that reports a switch and ignores it: the `_aref` variant is compiled either way.
      Self::Detail => cut_out,
      // Every rule whose switch is off, the classes that read no alpha at all, and the token rule `draw` answered.
      Self::Model | Self::EnvironmentMapped | Self::Tree | Self::Particle | Self::ScreenSet | Self::Opaque => {
        XraySurfaceDraw::Opaque
      }
    }
  }

  /// `Texture clamp`: whether the class samples its base clamped to the edge, which the particle and screen space
  /// classes write and start switched on.
  pub(crate) fn is_texture_clamped(self, blender: &ShaderBlender) -> bool {
    matches!(self, Self::Particle | Self::ScreenSet)
      && blender
        .boolean(Self::TEXTURE_CLAMP)
        .unwrap_or(Self::DEFAULT_TEXTURE_CLAMP)
  }

  /// Whether a tree class surface is an object stored as a tree, compiled with `tree_s` rather than `tree`
  /// (`blenders/Blender_tree_deferred.cpp`).
  pub(crate) fn is_object_lod(self, blender: &ShaderBlender) -> bool {
    self == Self::Tree && blender.boolean(Self::OBJECT_LOD).unwrap_or(false)
  }

  /// The cube an environment-mapped class binds as `s_env`, or `None` for another class or one naming no texture.
  pub(crate) fn environment(self, blender: &ShaderBlender) -> Option<String> {
    (self == Self::EnvironmentMapped)
      .then(|| blender.texture(Self::ENVIRONMENT_MARKER, Self::ENVIRONMENT_NAME))
      .flatten()
      .filter(|name| !name.is_empty() && !name.starts_with('$'))
      .map(str::to_owned)
  }

  /// The class's alpha switch, or `None` for a rule whose classes write none.
  fn switch(self) -> Option<&'static str> {
    match self {
      Self::Model => Some(Self::MODEL_SWITCH),
      Self::EnvironmentMapped => Some(Self::ENVIRONMENT_SWITCH),
      Self::LevelAref | Self::Tree | Self::Detail => Some(Self::LEVEL_SWITCH),
      Self::Particle | Self::ScreenSet | Self::Opaque => None,
    }
  }

  /// The class's alpha reference and the value its class starts from, or `None` for a rule whose classes write none.
  fn reference(self) -> Option<XraySurfaceAlphaReference> {
    let starting = |default: u8| XraySurfaceAlphaReference {
      property: Self::REFERENCE,
      default,
    };

    match self {
      Self::Model | Self::Particle | Self::ScreenSet => Some(starting(Self::DEFAULT_REFERENCE)),
      Self::LevelAref => Some(starting(Self::LEVEL_DEFAULT_REFERENCE)),
      Self::EnvironmentMapped | Self::Tree | Self::Detail | Self::Opaque => None,
    }
  }
}
