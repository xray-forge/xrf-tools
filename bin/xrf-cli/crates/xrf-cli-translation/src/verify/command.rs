use std::str::FromStr;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::XrayRootsArguments;
use xrf_cli_core::command::{CommandContext, CommandError, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::report::ReportVerdict;
use xrf_cli_core::terminal::CliJob;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_output::OutputOptions;
use xrf_report::Report;
use xrf_translation::{
  TranslationLanguage, TranslationRunPrinter, TranslationVerifier, TranslationVerifyOptions, TranslationVerifyResult,
};
use xrf_vfs::{XrayMountMode, XrayRoots};

use super::report::TranslationVerifyReport;

#[derive(Default)]
pub(crate) struct VerifyCommand;

impl GenericCommand for VerifyCommand {
  fn operation(&self) -> &'static str {
    "verify"
  }

  fn input(&self) -> CommandInput {
    CommandInput::roots(
      "Root with translation sources, or one source file. Repeat to layer roots, highest priority first",
      "Logical subtree to limit the run to, such as translations",
    )
  }

  fn declare(&self, command: Command) -> Command {
    command
      .about(
        "Verify that translation sources build into tables the game loads as written, and that every language has \
          every translation",
      )
      .arg(
        Arg::new("language")
          .help("Language to verify, or all of them")
          .short('l')
          .long("language")
          .required(false)
          .default_value("all")
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("strict")
          .help("Also exit with a check failure when any translation is missing")
          .long("strict")
          .required(false)
          .action(ArgAction::SetTrue),
      )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let language: &String = matches
      .get_one::<String>("language")
      .expect("Expected valid language for translation");

    let is_strict: bool = matches.get_flag("strict");

    let output: OutputOptions = context.get_output().clone();

    let options: TranslationVerifyOptions = TranslationVerifyOptions {
      job: CliJob::for_output(&output),
      is_strict,
      listener: TranslationRunPrinter::new_listener(&output),
      language: TranslationLanguage::from_str(language).map_err(XrfError::invalid)?,
      // The report names every missing translation.
      is_detailed: true,
    };

    let verify_result: XrfResult<TranslationVerifyResult> = match XrayRootsArguments::single_file_of(matches) {
      Some(file) => {
        xrf_output::info!(
          output,
          "Verifying translation file {}, language - {}",
          format_path(file),
          language
        );

        TranslationVerifier::verify_file(file, &options)
      }
      None => {
        let source: XrayMountMode = XrayRootsArguments::source_of(matches)?;
        let roots: XrayRoots = XrayRootsArguments::of(matches)?;

        xrf_output::info!(
          output,
          "Verifying translations in {} ({source}), language - {}",
          roots.describe(),
          language
        );

        TranslationVerifier::verify_roots(&roots, XrayRootsArguments::prefix_of(matches), &options)
      }
    };

    let result: TranslationVerifyResult = match verify_result {
      Ok(result) => result,
      // An unreadable source is an execution failure; only judged content is a check failure.
      Err(error @ XrfError::Io { .. }) => return Err(error.into()),
      Err(error) => {
        xrf_output::failure!(output, "Provided translations are invalid: {error}");
        context.set_result(|| TranslationVerifyReport::malformed(&error))?;

        return Err(CommandError::new_check_failed(1));
      }
    };

    // Missing translations are warnings, because a project in progress always has some and the game shows the id
    // instead. `--strict` fails on them. Text the game would refuse or mangle fails either way.
    let report: Report = if options.is_strict {
      result.to_report().into_strict()
    } else {
      result.to_report()
    };

    // Set before the verdict becomes an outcome, so a failing check still reports its findings.
    context.set_result(|| TranslationVerifyReport::new(&result, &report))?;

    xrf_output::info!(
      output,
      "Verified translation files in {}, {} checked, {} missing, {} the game would refuse or mangle",
      xrf_units::format_duration(result.duration),
      result.checked_translations_count,
      result.missing_translations_count,
      result.engine_findings.len()
    );

    ReportVerdict::print_findings(&output, &report);

    ReportVerdict::conclude(&output, &report, "Translation verification")
  }
}
