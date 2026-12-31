use std::path::PathBuf;
use std::str::FromStr;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{LinkPolicyArgument, XrayRootsArguments};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_error::XrfError;
use xrf_fs::format_path;
use xrf_output::OutputOptions;
use xrf_translation::{
  TranslationBuildOptions, TranslationBuildResult, TranslationBuilder, TranslationLanguage, TranslationRunPrinter,
};
use xrf_vfs::{XrayMountMode, XrayRoots};

#[derive(Default)]
pub(crate) struct BuildCommand;

impl GenericCommand for BuildCommand {
  fn operation(&self) -> &'static str {
    "build"
  }

  fn input(&self) -> CommandInput {
    CommandInput::roots(
      "Root with translation sources, or one source file. Repeat to layer roots, highest priority first",
      "Logical subtree to limit the run to, such as translations",
    )
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Build translation files into gamedata")
      .arg(
        Arg::new("dest")
          .help("Directory to write the built string tables into")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("language")
          .help("Language to build, or all of them")
          .short('l')
          .long("language")
          .required(false)
          .default_value("all")
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("sort")
          .help("Keep the source order instead of sorting dynamic translation files")
          .long("no-sort")
          .required(false)
          .action(ArgAction::SetFalse),
      )
      .arg(
        Arg::new("force")
          .help("Overwrite existing string tables. Without it, an existing one stops the build before it writes any")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      );

    LinkPolicyArgument::declare(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let output_directory: &PathBuf = matches
      .get_one::<PathBuf>("dest")
      .expect("Expected valid output directory path to be provided");

    let language: &String = matches
      .get_one::<String>("language")
      .expect("Expected valid language for translation");

    let is_sorted: bool = matches.get_flag("sort");
    let output: OutputOptions = context.get_output().clone();

    let options: TranslationBuildOptions = TranslationBuildOptions {
      job: CliJob::for_output(&output),
      is_sorted,
      listener: TranslationRunPrinter::new_listener(&output),
      output_directory: output_directory.clone(),
      language: TranslationLanguage::from_str(language).map_err(XrfError::invalid)?,
      link_policy: LinkPolicyArgument::of(matches),
      is_forced: matches.get_flag("force"),
    };

    let result: TranslationBuildResult = match XrayRootsArguments::single_file_of(matches) {
      Some(file) => {
        xrf_output::info!(
          output,
          "Building translation {}, language - {}, sorted - {}",
          format_path(file),
          language,
          is_sorted
        );

        TranslationBuilder::build_file(file, &options)?
      }
      None => {
        let source: XrayMountMode = XrayRootsArguments::source_of(matches)?;
        let roots: XrayRoots = XrayRootsArguments::of(matches)?;

        xrf_output::info!(
          output,
          "Building translations in {} ({source}), language - {}, sorted - {}",
          roots.describe(),
          language,
          is_sorted
        );

        TranslationBuilder::build_roots(&roots, XrayRootsArguments::prefix_of(matches), &options)?
      }
    };

    xrf_output::success!(
      output,
      "Built translation files in {}",
      xrf_units::format_duration(result.duration)
    );

    context.set_result(|| &result)?;

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use clap::ArgMatches;
  use xrf_cli_core::command::GenericCommand;

  use super::BuildCommand;

  fn parse_matches(extra: &[&str]) -> ArgMatches {
    let mut arguments = vec!["build", "translations", "--dest", "output"];

    arguments.extend_from_slice(extra);

    BuildCommand.init().try_get_matches_from(arguments).unwrap()
  }

  #[test]
  fn translations_are_sorted_unless_source_order_is_requested() {
    assert!(parse_matches(&[]).get_flag("sort"));
    assert!(!parse_matches(&["--no-sort"]).get_flag("sort"));
  }
}
