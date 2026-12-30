use xrf_definition::DefinitionIssue;
use xrf_report::{Finding, RuleId, Severity};

/// Rule that a model breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ModelRule {
  UnreadableFile,
  /// A definition names a file that is not there.
  MissingSource,
  /// No definition names the file.
  Undescribed,
  SeveralSkeletons,
  MissingBone,
  UnknownMaterial,
  /// A definition replaces a material that its file does not have.
  MissingMaterial,
  MissingTexture,
  EmbeddedImage,
  BrokenShape,
  DoubledShape,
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
    let create = if self.is_failure() {
      Finding::failure
    } else {
      Finding::warning
    };

    create(RuleId::of_static(self.get_id()), None, message)
  }

  /// Creates the finding of an issue in a definition.
  pub(crate) fn report_issue(issue: &DefinitionIssue) -> Finding {
    let create = match issue.severity {
      Severity::Failure => Finding::failure,
      Severity::Warning => Finding::warning,
    };

    create(
      RuleId::of_static(Self::DEFINITION),
      Some(issue.location.to_string()),
      issue.describe(),
    )
  }

  /// Returns whether the game cannot use what breaks the rule. The rest is a likely mistake.
  fn is_failure(self) -> bool {
    match self {
      Self::UnreadableFile
      | Self::MissingSource
      | Self::SeveralSkeletons
      | Self::MissingBone
      | Self::UnknownMaterial
      | Self::MissingMaterial
      | Self::BrokenShape
      | Self::ForeignClip
      | Self::ClipRate
      | Self::MissingClip
      | Self::MissingMask => true,
      Self::Undescribed
      | Self::MissingTexture
      | Self::EmbeddedImage
      | Self::DoubledShape
      | Self::LateClip
      | Self::ClipTarget
      | Self::MissingClipSet
      | Self::UncheckedNames => false,
    }
  }

  fn get_id(self) -> &'static str {
    match self {
      Self::UnreadableFile => "model.unreadable",
      Self::MissingSource => "model.missing-source",
      Self::Undescribed => "model.undescribed",
      Self::SeveralSkeletons => "model.several-skeletons",
      Self::MissingBone => "model.missing-bone",
      Self::UnknownMaterial => "model.unknown-material",
      Self::MissingMaterial => "model.missing-material",
      Self::MissingTexture => "model.missing-texture",
      Self::EmbeddedImage => "model.embedded-image",
      Self::BrokenShape => "model.broken-shape",
      Self::DoubledShape => "model.doubled-shape",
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
