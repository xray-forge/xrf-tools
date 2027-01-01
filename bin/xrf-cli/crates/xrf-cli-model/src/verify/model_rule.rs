use xrf_definition::{DefinitionIssue, DefinitionLocation};
use xrf_report::{Finding, RuleId, Severity};

/// Rule that a model breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ModelRule {
  UnreadableFile,
  /// The game's own reader refuses the file.
  RefusedModel,
  /// A definition names a file that is not there or is no glTF file.
  MissingSource,
  /// No definition names the file.
  Undescribed,
  /// A definition file is where the game does not look for one.
  UnreadDefinition,
  MissingBone,
  /// A rig does not list a bone that has a hit shape.
  UnlistedBone,
  /// Two masks of a rig have one bone.
  SharedBone,
  /// A limit of a joint has its greatest value first.
  JointLimit,
  /// A definition puts in a material that names no texture.
  UnknownMaterial,
  /// A definition replaces a material that its file does not have.
  MissingMaterial,
  MissingTexture,
  /// A picture that a material is drawn with does not decode.
  UnreadableImage,
  /// A picture is a copy of a texture of the game data.
  EmbeddedImage,
  /// A picture is one that the game does not draw.
  UnusedImage,
  /// A picture is moved, turned or scaled on its UV map, which the game does not do.
  TextureTransform,
  ForeignClip,
  ClipRate,
  MissingClip,
  LateClip,
  ClipTarget,
  MissingMask,
  MissingClipSet,
  /// A definition elsewhere does not read, so names were not looked up.
  UncheckedNames,
}

impl ModelRule {
  /// Rule of an issue that the schemas of the definitions find.
  const DEFINITION: &'static str = "model.definition";

  /// Creates the finding that a file or a definition breaks the rule, without its place.
  pub(crate) fn report(self, message: impl Into<String>) -> Finding {
    let severity: Severity = if self.is_failure() {
      Severity::Failure
    } else {
      Severity::Warning
    };

    Finding::new(severity, RuleId::of_static(self.get_id()), None, message)
  }

  /// Creates the finding that the line of a definition at `location` breaks the rule.
  pub(crate) fn report_at(self, location: &DefinitionLocation, message: impl Into<String>) -> Finding {
    self.report(message).with_subject(Some(location.to_string()))
  }

  /// Creates the finding of an issue in a definition.
  pub(crate) fn report_issue(issue: &DefinitionIssue) -> Finding {
    Finding::new(
      issue.severity,
      RuleId::of_static(Self::DEFINITION),
      Some(issue.location.to_string()),
      issue.describe(),
    )
  }

  /// Returns whether the game cannot use what breaks the rule. The rest is a likely mistake.
  fn is_failure(self) -> bool {
    match self {
      Self::UnreadableFile
      | Self::RefusedModel
      | Self::MissingSource
      | Self::MissingBone
      | Self::JointLimit
      | Self::UnknownMaterial
      | Self::MissingMaterial
      | Self::ForeignClip
      | Self::ClipRate
      | Self::MissingClip
      | Self::MissingMask
      | Self::UnreadableImage => true,
      Self::Undescribed
      | Self::UnreadDefinition
      | Self::UnlistedBone
      | Self::SharedBone
      | Self::MissingTexture
      | Self::EmbeddedImage
      | Self::UnusedImage
      | Self::TextureTransform
      | Self::LateClip
      | Self::ClipTarget
      | Self::MissingClipSet
      | Self::UncheckedNames => false,
    }
  }

  fn get_id(self) -> &'static str {
    match self {
      Self::UnreadableFile => "model.unreadable",
      Self::RefusedModel => "model.refused",
      Self::MissingSource => "model.missing-source",
      Self::Undescribed => "model.undescribed",
      Self::UnreadDefinition => "model.unread-definition",
      Self::MissingBone => "model.missing-bone",
      Self::UnlistedBone => "model.unlisted-bone",
      Self::SharedBone => "model.shared-bone",
      Self::JointLimit => "model.joint-limit",
      Self::UnknownMaterial => "model.unknown-material",
      Self::MissingMaterial => "model.missing-material",
      Self::MissingTexture => "model.missing-texture",
      Self::UnreadableImage => "model.unreadable-image",
      Self::EmbeddedImage => "model.embedded-image",
      Self::UnusedImage => "model.unused-image",
      Self::TextureTransform => "model.texture-transform",
      Self::ForeignClip => "model.foreign-clip",
      Self::ClipRate => "model.clip-rate",
      Self::MissingClip => "model.missing-clip",
      Self::LateClip => "model.late-clip",
      Self::ClipTarget => "model.clip-target",
      Self::MissingMask => "model.missing-mask",
      Self::MissingClipSet => "model.missing-clip-set",
      Self::UncheckedNames => "model.unchecked-names",
    }
  }
}
