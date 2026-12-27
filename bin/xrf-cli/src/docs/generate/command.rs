use std::path::{Path, PathBuf};

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::command::{CommandContext, CommandError, CommandInput, CommandResult, GenericCommand};
use xrf_fs::{GeneratedFiles, GeneratedFilesWrite, format_path};
use xrf_output::OutputOptions;

use super::group_reference::GroupReference;
use super::markdown_renderer::{GENERATED_HEADER, ReferenceMarkdownRenderer};
use super::report::DocsGenerateReport;
use crate::command_registry::CommandRegistry;

#[derive(Default)]
pub(crate) struct GenerateCommand;

impl GenericCommand for GenerateCommand {
  fn operation(&self) -> &'static str {
    "generate"
  }

  fn input(&self) -> CommandInput {
    CommandInput::None
  }

  fn declare(&self, command: Command) -> Command {
    command
      .about("Generate the Markdown reference of every CLI command")
      .arg(
        Arg::new("dest")
          .help("Directory to generate the whole reference into")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("check")
          .help("Check that the existing reference is up to date without writing it")
          .short('c')
          .long("check")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("force")
          .help(
            "Write even if the directory holds Markdown pages this command did not generate, replacing those of the \
              same name and leaving the others. Without it, such a page stops the run before anything is written",
          )
          .short('f')
          .long("force")
          .conflicts_with("check")
          .action(ArgAction::SetTrue),
      )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let output_directory: &PathBuf = matches
      .get_one::<PathBuf>("dest")
      .expect("Expected valid output directory to be provided");

    let output: OutputOptions = context.get_output().clone();

    let groups: Vec<GroupReference> = CommandRegistry::list_all()
      .iter()
      .map(GroupReference::from_group)
      .collect();

    let pages: GeneratedFiles = GeneratedFiles::new(GENERATED_HEADER, ReferenceMarkdownRenderer::render_pages(&groups));

    if matches.get_flag("check") {
      Self::check_pages(context, output_directory, &pages, &output)
    } else {
      Self::write_pages(context, output_directory, &pages, matches.get_flag("force"), &output)
    }
  }
}

impl GenerateCommand {
  /// Writes the generated pages and removes the stale ones left by a renamed group.
  fn write_pages(
    context: &mut CommandContext,
    directory: &Path,
    pages: &GeneratedFiles,
    is_forced: bool,
    output: &OutputOptions,
  ) -> CommandResult {
    let GeneratedFilesWrite { removed, kept } = pages.write(directory, is_forced)?;

    for name in &kept {
      xrf_output::info!(output, "Left a page it did not generate: {name}");
    }

    for name in &removed {
      xrf_output::info!(output, "Removed stale documentation page: {name}");
    }

    xrf_output::success!(
      output,
      "Generated {} documentation pages in {}",
      pages.len(),
      format_path(directory)
    );

    context.set_result(|| DocsGenerateReport::written(directory, pages.len(), removed))
  }

  fn check_pages(
    context: &mut CommandContext,
    directory: &Path,
    pages: &GeneratedFiles,
    output: &OutputOptions,
  ) -> CommandResult {
    let stale: Vec<String> = pages.list_drift(directory)?.iter().map(ToString::to_string).collect();

    if stale.is_empty() {
      xrf_output::success!(
        output,
        "CLI documentation in {} is up to date ({} pages)",
        format_path(directory),
        pages.len()
      );
    } else {
      xrf_output::failure!(
        output,
        "CLI documentation in {} is stale, regenerate it with 'xrf-cli docs generate':",
        format_path(directory)
      );

      for name in &stale {
        xrf_output::failure!(output, "  {name}");
      }
    }

    let drifted: usize = stale.len();

    // Deposited before the verdict is returned, so a failed check still reports its drift.
    context.set_result(|| DocsGenerateReport::checked(directory, pages.len(), stale))?;

    if drifted == 0 {
      Ok(())
    } else {
      Err(CommandError::new_check_failed(drifted))
    }
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use clap::ArgMatches;
  use xrf_cli_core::command::command_testing::run_command;
  use xrf_cli_core::command::{CommandResult, GenericCommand};
  use xrf_testing::GeneratedResources;

  use super::{GENERATED_HEADER, GenerateCommand};

  fn parse_matches(extra: &[&str]) -> ArgMatches {
    let mut arguments = vec!["generate", "--dest", "docs"];

    arguments.extend_from_slice(extra);

    GenerateCommand.init().try_get_matches_from(arguments).unwrap()
  }

  fn generate(directory: &Path, extra: &[&str]) -> CommandResult {
    let mut arguments: Vec<String> = vec![
      String::from("generate"),
      String::from("--dest"),
      directory.display().to_string(),
      String::from("--silent"),
    ];

    arguments.extend(extra.iter().map(|argument| String::from(*argument)));

    run_command(&GenerateCommand, &arguments)
  }

  fn create_reference(name: &str, extra: &[(&str, String)]) -> CommandResult<PathBuf> {
    let directory: PathBuf = GeneratedResources::create_dir(&format!("docs_generate/{name}"))?;

    generate(&directory, &[])?;

    for (page, content) in extra {
      xrf_fs::write(directory.join(page), content)?;
    }

    Ok(directory)
  }

  #[test]
  fn check_mode_is_disabled_by_default() {
    assert!(!parse_matches(&[]).get_flag("check"));
    assert!(parse_matches(&["--check"]).get_flag("check"));
  }

  #[test]
  fn refuses_unforced_a_page_it_did_not_generate_and_writes_nothing() -> CommandResult {
    let directory: PathBuf = create_reference(
      "foreign",
      &[
        ("notes.md", String::from("# Notes\n")),
        ("renamed.md", format!("{GENERATED_HEADER}\n\n# Renamed commands\n")),
        ("README.md", String::from("# Hand-written index\n")),
      ],
    )?;

    let error: String = generate(&directory, &[])
      .expect_err("a page it did not generate is there")
      .to_string();

    assert!(error.contains("(README.md, notes.md)"), "{error}");
    assert!(directory.join("renamed.md").is_file());
    assert_eq!(
      xrf_fs::read_to_string(directory.join("README.md"))?,
      "# Hand-written index\n"
    );

    Ok(())
  }

  #[test]
  fn forced_replaces_a_page_of_its_name_and_leaves_the_others() -> CommandResult {
    let directory: PathBuf = create_reference(
      "forced",
      &[
        ("notes.md", String::from("# Notes\n")),
        ("README.md", String::from("# Hand-written index\n")),
      ],
    )?;

    generate(&directory, &["--force"])?;

    assert_eq!(xrf_fs::read_to_string(directory.join("notes.md"))?, "# Notes\n");
    assert!(xrf_fs::read_to_string(directory.join("README.md"))?.starts_with(GENERATED_HEADER));

    Ok(())
  }
}
