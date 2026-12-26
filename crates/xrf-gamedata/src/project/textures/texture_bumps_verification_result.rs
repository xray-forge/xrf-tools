use xrf_report::Finding;

use crate::project::gamedata_check_result::GamedataCheckResult;
use crate::project::gamedata_verification_status::GamedataVerificationStatus;

/// Result of resolving the bump declaration of every `.thm` as the renderer does.
#[derive(Default)]
pub(crate) struct GamedataTextureBumpsVerificationResult {
  /// Failures for a substituted bump or a descriptor that does not read. Warnings for a missing companion, a
  /// declaration the engine never reads, and bytes past a chunk's fields.
  pub(crate) findings: Vec<Finding>,
  /// Descriptors that make the renderer bind a bump pair.
  pub(crate) checked_bumps_count: u32,
  /// Declared bumps that do not resolve. The engine binds a dummy or the not-existing texture, so the surface is flat
  /// at the cost of the bump shader.
  pub(crate) unresolved_bumps_count: u32,
  /// Declared bumps that resolve but whose `#` companion does not. The engine binds `ed\ed_dummy_bump#`, which loses
  /// parallax and the correction of the DXT normal, but the surface is still bumped. Vanilla ships one such pair. A
  /// pair missing both halves counts only as unresolved.
  pub(crate) missing_companions_count: u32,
  /// Descriptors asking for a bump the engine never binds: a texture type that `LoadTHM` skips, or a used mode without
  /// a name. Harmless at run time; vanilla ships two.
  pub(crate) invalid_bump_declarations_count: u32,
  /// Descriptors with bytes past a chunk's fields, which some texture packs write and no engine reads.
  pub(crate) trailing_descriptors_count: u32,
}

impl GamedataCheckResult for GamedataTextureBumpsVerificationResult {
  fn get_status(&self) -> GamedataVerificationStatus {
    // Warnings mark what the engine tolerates, and only a strict run fails on them.
    GamedataVerificationStatus::from_findings(&self.findings)
  }

  fn get_summary(&self) -> String {
    let mut message: String = format!(
      "{}/{} declared bumps resolved",
      self.checked_bumps_count - self.unresolved_bumps_count,
      self.checked_bumps_count
    );

    if self.missing_companions_count > 0 {
      message.push_str(&format!(
        ", {} bumps without a companion",
        self.missing_companions_count
      ));
    }

    if self.invalid_bump_declarations_count > 0 {
      message.push_str(&format!(
        ", {} bump declarations the engine never reads",
        self.invalid_bump_declarations_count
      ));
    }

    if self.trailing_descriptors_count > 0 {
      message.push_str(&format!(
        ", {} descriptors with bytes past their fields",
        self.trailing_descriptors_count
      ));
    }

    message
  }

  fn get_findings(&self) -> &[Finding] {
    &self.findings
  }
}

#[cfg(test)]
mod tests {
  use xrf_report::Finding;

  use super::GamedataTextureBumpsVerificationResult;
  use crate::project::gamedata_check_result::GamedataCheckResult;
  use crate::project::gamedata_finding_factory::GamedataFindingFactory;
  use crate::project::gamedata_verification_rule::GamedataVerificationRule;
  use crate::project::gamedata_verification_status::GamedataVerificationStatus;

  fn finding(rule: GamedataVerificationRule) -> Finding {
    GamedataFindingFactory::for_asset(rule, "textures/a.thm", "message")
  }

  fn warning(rule: GamedataVerificationRule) -> Finding {
    GamedataFindingFactory::warning_for_asset(rule, "textures/a.thm", "message")
  }

  #[test]
  fn a_missing_bump_fails() {
    let result: GamedataTextureBumpsVerificationResult = GamedataTextureBumpsVerificationResult {
      checked_bumps_count: 2,
      unresolved_bumps_count: 1,
      findings: vec![finding(GamedataVerificationRule::TexturesBump)],
      ..Default::default()
    };

    assert_eq!(result.get_status(), GamedataVerificationStatus::Failed);
    assert_eq!(result.get_summary(), "1/2 declared bumps resolved");

    let clean: GamedataTextureBumpsVerificationResult = GamedataTextureBumpsVerificationResult {
      checked_bumps_count: 1,
      ..Default::default()
    };

    assert_eq!(clean.get_status(), GamedataVerificationStatus::Passed);
    assert_eq!(clean.get_summary(), "1/1 declared bumps resolved");
  }

  #[test]
  fn passes_with_what_the_engine_tolerates_and_names_it() {
    let result: GamedataTextureBumpsVerificationResult = GamedataTextureBumpsVerificationResult {
      checked_bumps_count: 1,
      missing_companions_count: 1,
      invalid_bump_declarations_count: 1,
      trailing_descriptors_count: 2,
      findings: vec![
        warning(GamedataVerificationRule::TexturesBumpCompanion),
        warning(GamedataVerificationRule::TexturesBumpDeclaration),
        warning(GamedataVerificationRule::TexturesChunkResidue),
      ],
      ..Default::default()
    };

    assert_eq!(result.get_status(), GamedataVerificationStatus::Passed);
    assert_eq!(
      result.get_summary(),
      "1/1 declared bumps resolved, 1 bumps without a companion, 1 bump declarations the engine never reads, 2 \
       descriptors with bytes past their fields"
    );
  }
}
