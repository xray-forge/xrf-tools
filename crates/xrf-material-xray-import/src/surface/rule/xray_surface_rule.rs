use xray_shaders::{ShaderBlender, ShaderBlenderClass};

use crate::surface::XraySurfaceDraw;
use crate::surface::rule::{XrayParticleBlending, XrayScreenSetBlending, XraySurfaceAlpha, XraySurfaceAlphaReference};

/// Alpha rule of a blender class: the properties it reads and the pass the deferred renderer compiles from them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum XraySurfaceRule {
  /// `B_MODEL`, the class of almost every mesh surface, and the only rule whose reference decides the pass
  /// (`blenders/blender_deffer_model.cpp`).
  Model,
  /// `B_MODEL_EbB` and `B_LmEbB`: only a switch, with a forward pass that tests alpha against zero
  /// (`blenders/Blender_Model_EbB_deferred.cpp`).
  EnvironmentMapped,
  /// `B_DEFAULT_AREF` and `B_VERT_AREF`: cut out unless the switch asks for blending, the opposite of [`Self::Model`]
  /// (`blenders/blender_deffer_aref.cpp`).
  LevelAref,
  /// `B_TREE`: the switch is the aref flag of `uber_deffer` (`blenders/Blender_tree_deferred.cpp`).
  Tree,
  /// `B_DETAIL`: always the `_aref` shader variant, whatever the switch says
  /// (`blenders/Blender_detail_still_deferred.cpp`).
  Detail,
  /// `B_PARTICLE`: a token selects the blend equation, and each forward pass tests alpha against zero
  /// (`blenders/Blender_Particle_deferred.cpp`).
  Particle,
  /// `B_SCREEN_SET`: a token selects the blend equation (`blenders/Blender_Screen_SET.cpp`). A level uses it for
  /// decals, glows and LOD impostors.
  ScreenSet,
  /// Classes that read no alpha, so their surfaces are always opaque.
  Opaque,
}

impl XraySurfaceRule {
  /// Alpha switch of `B_MODEL` (`blenders/Blender_Model.cpp`).
  const MODEL_SWITCH: &'static str = "Use alpha-channel";
  /// Alpha switch of the level and scenery classes (`blenders/blender_deffer_aref.cpp`, `blenders/Blender_tree.cpp`).
  const LEVEL_SWITCH: &'static str = "Alpha-blend";
  /// Alpha switch of the environment-mapped classes, with a capital B (`blenders/Blender_Model_EbB.cpp`).
  const ENVIRONMENT_SWITCH: &'static str = "Alpha-Blend";
  /// Marker and name of the cube texture of the environment-mapped classes (`blenders/Blender_Model_EbB.cpp`).
  const ENVIRONMENT_MARKER: &'static str = "Environment map";
  const ENVIRONMENT_NAME: &'static str = "Name";
  /// Switch of the tree class for an object stored as a tree, `oNotAnTree` (`blenders/Blender_tree.cpp`).
  const OBJECT_LOD: &'static str = "Object LOD";
  /// Switch of the particle class for clamped texture addressing (`blenders/Blender_Particle.cpp`).
  const TEXTURE_CLAMP: &'static str = "Texture clamp";
  /// Alpha reference of the classes that write one (`blenders/Blender_Model.cpp`).
  const REFERENCE: &'static str = "Alpha ref";

  /// Reference below which an alpha-blended model surface takes a forward pass instead of the deferred one.
  const FORWARD_REFERENCE_LIMIT: u8 = 16;

  /// Forward pass reference of the rules without one of their own, `r_Pass(..., TRUE, 0)`
  /// (`blenders/blender_deffer_model.cpp`, `blenders/Blender_Model_EbB_deferred.cpp`).
  const BLENDED_DEFAULT_REFERENCE: u8 = 0;

  /// Default `Alpha ref` of `B_MODEL`, `B_PARTICLE` and `B_SCREEN_SET`, set by their constructors
  /// (`CBlender_deffer_model`, `CBlender_Particle`, `CBlender_Screen_SET`).
  const DEFAULT_REFERENCE: u8 = 32;
  /// Default `Alpha ref` of the level cut-out classes (`CBlender_deffer_aref::CBlender_deffer_aref`).
  const LEVEL_DEFAULT_REFERENCE: u8 = 200;
  /// Default `Texture clamp` of both classes that write it.
  const DEFAULT_TEXTURE_CLAMP: bool = true;

  /// Returns the rule of a class, or `None` for a class without one here.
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

  /// Reads the alpha properties of this rule, with the class's defaults for missing ones.
  pub(crate) fn read(self, blender: &ShaderBlender) -> XraySurfaceAlpha {
    XraySurfaceAlpha::read(blender, self.switch(), self.reference())
  }

  /// Returns whether a surface drawn this way can bind a bump pair and a detail.
  ///
  /// `uber_deffer` binds them in every deferred pass. The forward pass of a blended surface (`model_def_lq`,
  /// `model_env_lq`, `lmapE`, `vert`) binds only the base texture.
  pub(crate) fn is_deferred(draw: XraySurfaceDraw) -> bool {
    !matches!(draw, XraySurfaceDraw::Blended { .. })
  }

  /// Returns the draw mode the renderer compiles for a blender.
  pub(crate) fn draw(self, blender: &ShaderBlender, alpha: XraySurfaceAlpha) -> XraySurfaceDraw {
    // Like the engine's `switch`, a token index that no version of the class defines leaves the surface opaque.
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

  /// Returns the draw mode of the classes whose alpha is a switch and a reference.
  fn compile(self, alpha: XraySurfaceAlpha) -> XraySurfaceDraw {
    let cut_out: XraySurfaceDraw = XraySurfaceDraw::AlphaTested {
      reference: XraySurfaceDraw::DEFERRED_ALPHA_REFERENCE,
    };
    let blended: XraySurfaceDraw = XraySurfaceDraw::Blended {
      reference: alpha.reference.unwrap_or(Self::BLENDED_DEFAULT_REFERENCE),
    };

    // No wildcard, so a rule added to `of` cannot silently become opaque.
    match self {
      // Strict sorting always takes the forward pass, and so does a low reference with alpha on. Otherwise a surface
      // with alpha on is cut out at the shader's constant.
      Self::Model if alpha.is_strict_sorting => blended,
      Self::Model if alpha.is_switched_on() => {
        let is_forward: bool = alpha
          .reference
          .is_some_and(|reference| reference < Self::FORWARD_REFERENCE_LIMIT);

        if is_forward { blended } else { cut_out }
      }
      Self::EnvironmentMapped if alpha.is_switched_on() => blended,
      // The switch is inverted: off cuts out, on leaves the deferred path.
      Self::LevelAref => {
        if alpha.is_switched_on() {
          blended
        } else {
          cut_out
        }
      }
      Self::Tree if alpha.is_switched_on() => cut_out,
      // The class writes a switch but compiles the `_aref` variant either way.
      Self::Detail => cut_out,
      // Rules with their switch off, classes without alpha, and the token rules that `draw` handles.
      Self::Model | Self::EnvironmentMapped | Self::Tree | Self::Particle | Self::ScreenSet | Self::Opaque => {
        XraySurfaceDraw::Opaque
      }
    }
  }

  /// Returns whether the class samples its base texture clamped, `Texture clamp`, which only the particle and
  /// screen-space classes write.
  pub(crate) fn is_texture_clamped(self, blender: &ShaderBlender) -> bool {
    matches!(self, Self::Particle | Self::ScreenSet)
      && blender
        .boolean(Self::TEXTURE_CLAMP)
        .unwrap_or(Self::DEFAULT_TEXTURE_CLAMP)
  }

  /// Returns whether a tree surface is an object stored as a tree, compiled with `tree_s` instead of `tree`
  /// (`blenders/Blender_tree_deferred.cpp`).
  pub(crate) fn is_object_lod(self, blender: &ShaderBlender) -> bool {
    self == Self::Tree && blender.boolean(Self::OBJECT_LOD).unwrap_or(false)
  }

  /// Returns the cube an environment-mapped class binds as `s_env`, or `None` for another class or one that names no
  /// texture.
  pub(crate) fn environment(self, blender: &ShaderBlender) -> Option<String> {
    (self == Self::EnvironmentMapped)
      .then(|| blender.texture(Self::ENVIRONMENT_MARKER, Self::ENVIRONMENT_NAME))
      .flatten()
      .filter(|name| !name.is_empty() && !name.starts_with('$'))
      .map(str::to_owned)
  }

  /// Returns the name of the class's alpha switch, or `None` for a class that writes none.
  fn switch(self) -> Option<&'static str> {
    match self {
      Self::Model => Some(Self::MODEL_SWITCH),
      Self::EnvironmentMapped => Some(Self::ENVIRONMENT_SWITCH),
      Self::LevelAref | Self::Tree | Self::Detail => Some(Self::LEVEL_SWITCH),
      Self::Particle | Self::ScreenSet | Self::Opaque => None,
    }
  }

  /// Returns the class's alpha reference and its default, or `None` for a class that writes none.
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
