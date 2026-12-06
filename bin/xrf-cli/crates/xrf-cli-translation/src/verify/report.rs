use serde::Serialize;
use xrf_error::XrfError;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Status};
use xrf_translation::{TranslationVerifyLanguageSummary, TranslationVerifyResult};

/// What a `translation verify` run reports to a machine: the counts, the per-language table and the shared report, whose
/// checks carry the run's duration.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TranslationVerifyReport {
  checked_translations: u32,
  /// One row per file and language, so "which languages are incomplete" is answerable without reading every finding:
  /// there are 149,979 of them for a two-language mod checked against eight.
  languages: Vec<TranslationVerifyLanguageSummary>,
  missing_translations: u32,
  /// What the game would refuse or mangle, each one a finding of the engine check.
  engine_findings: u32,
  #[serde(flatten)]
  report: Report,
}

impl TranslationVerifyReport {
  /// The run's counts beside the report it concluded on, lenient or strict.
  pub(crate) fn new(result: &TranslationVerifyResult, report: &Report) -> Self {
    Self {
      checked_translations: result.checked_translations_count,
      languages: result.languages.clone(),
      missing_translations: result.missing_translations_count,
      engine_findings: result.engine_findings.len() as u32,
      report: report.clone(),
    }
  }

  /// A source that could not be read as translations, judged as one finding: nothing in it was checked.
  pub(crate) fn malformed(error: &XrfError) -> Self {
    Self {
      checked_translations: 0,
      languages: Vec::new(),
      missing_translations: 0,
      engine_findings: 0,
      report: Report::new(vec![CheckReport::new(
        CheckId::of_static(TranslationVerifyResult::COMPLETENESS_CHECK),
        Status::Failed,
        None,
        vec![Finding::failure(
          RuleId::of_static("translations.source"),
          None,
          error.to_string(),
        )],
      )]),
    }
  }
}

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::PathBuf;

  use xrf_error::XrfError;
  use xrf_test_utils::GeneratedResources;
  use xrf_translation::{TranslationLanguage, TranslationVerifier, TranslationVerifyOptions};

  use super::TranslationVerifyReport;

  fn options(language: TranslationLanguage) -> TranslationVerifyOptions {
    TranslationVerifyOptions {
      is_strict: false,
      job: Default::default(),
      listener: None,
      language,
      is_detailed: true,
    }
  }

  #[test]
  fn reports_missing_translations_as_structured_findings() {
    let root: PathBuf = GeneratedResources::create_dir("translation_verify/report").unwrap();
    let translation_path: PathBuf = root.join("dialogs.json");

    fs::write(&translation_path, r#"{"st_dialog_hello":{"ukr":null}}"#).unwrap();

    let result = TranslationVerifier::verify_file(&translation_path, &options(TranslationLanguage::Ukrainian)).unwrap();
    let json: serde_json::Value =
      serde_json::to_value(TranslationVerifyReport::new(&result, &result.to_report().into_strict())).unwrap();

    fs::remove_dir_all(&root).unwrap();

    assert_eq!(json["status"], "failed");
    assert_eq!(json["checkedTranslations"], 1);
    assert_eq!(json["missingTranslations"], 1);
    assert_eq!(json["engineFindings"], 0);
    assert_eq!(json["languages"][0]["missing"], 1);
    assert_eq!(json["checks"][0]["id"], "translations");
    assert_eq!(json["checks"][0]["status"], "failed");
    assert_eq!(json["checks"][0]["findings"][0]["ruleId"], "translations.missing");
    assert_eq!(json["checks"][0]["findings"][0]["severity"], "warning");
    assert_eq!(
      json["checks"][0]["findings"][0]["subject"],
      xrf_utils::format_portable_path(&translation_path)
    );
    assert_eq!(json["checks"][1]["id"], "translations.engine");
    assert_eq!(json["checks"][1]["status"], "passed");
  }

  #[test]
  fn reports_what_the_game_would_mangle_as_engine_findings() {
    let root: PathBuf = GeneratedResources::create_dir("translation_verify/engine").unwrap();
    let translation_path: PathBuf = root.join("dialogs.json");

    fs::write(&translation_path, r#"{"st_dialog_hello":{"eng":"José"}}"#).unwrap();

    let result = TranslationVerifier::verify_file(&translation_path, &options(TranslationLanguage::English)).unwrap();
    let json: serde_json::Value =
      serde_json::to_value(TranslationVerifyReport::new(&result, &result.to_report())).unwrap();

    fs::remove_dir_all(&root).unwrap();

    assert_eq!(json["missingTranslations"], 0);
    assert_eq!(json["engineFindings"], 1);
    assert_eq!(json["status"], "failed");
    assert_eq!(json["checks"][1]["status"], "failed");
    assert_eq!(json["checks"][1]["findings"][0]["severity"], "failure");
    assert_eq!(json["checks"][1]["findings"][0]["ruleId"], "translations.unencodable");
  }

  /// A malformed source is judged content, so it reaches the report as a finding rather than leaving none.
  #[test]
  fn reports_a_malformed_source_as_one_finding() {
    let json: serde_json::Value = serde_json::to_value(TranslationVerifyReport::malformed(
      &XrfError::new_parsing_error("Expected a JSON object"),
    ))
    .unwrap();

    assert_eq!(json["status"], "failed");
    assert_eq!(json["checkedTranslations"], 0);
    assert_eq!(json["checks"][0]["findings"][0]["ruleId"], "translations.source");
    assert_eq!(json["checks"][0]["findings"][0]["subject"], serde_json::Value::Null);
  }
}
