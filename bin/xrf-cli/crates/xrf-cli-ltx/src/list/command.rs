use std::path::PathBuf;

use clap::{ArgMatches, Command};
use xrf_cli_core::arguments::{InputArgument, LtxDialectArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_fs::format_path;
use xrf_ltx::LtxDocumentSource;
use xrf_ltx_inspect::{LtxInventory, LtxInventoryFile, LtxInventoryReader, LtxInventoryRole};
use xrf_ltx_project::LtxProject;
use xrf_output::OutputOptions;

use crate::ltx_installation::LtxInstallation;
use crate::ltx_project_opening::LtxProjectOpening;

#[derive(Default)]
pub(crate) struct ListCommand;

impl GenericCommand for ListCommand {
  fn operation(&self) -> &'static str {
    "list"
  }

  fn input(&self) -> CommandInput {
    LtxInstallation::input()
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command.about("List the LTX configs a project holds, and the role each one plays");

    LtxDialectArgument::declare(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);

    let output: OutputOptions = context.get_output().clone();

    xrf_output::heading!(output, "List path: {}", format_path(path));

    let project: LtxProject = LtxProjectOpening::open(path, matches, &output)?;
    let source = project.document_source();
    let inventory: LtxInventory = LtxInventoryReader::new(&project, &source as &dyn LtxDocumentSource).read()?;

    for file in &inventory.files {
      xrf_output::info!(output, "{}", Self::describe(file, context.is_verbose()));
    }

    xrf_output::success!(output, "{}", Self::summarize(&inventory));

    context.set_result(|| &inventory)?;

    Ok(())
  }
}

impl ListCommand {
  /// Formats one config as a line: its path, its role, its includers and whether it is archived.
  fn describe(file: &LtxInventoryFile, is_verbose: bool) -> String {
    let role: String = match &file.role {
      LtxInventoryRole::EntryPoint => String::from("entry point"),
      LtxInventoryRole::SchemeFile => String::from("scheme"),
      LtxInventoryRole::Attachment => String::from("attachment"),
      LtxInventoryRole::Included => String::from("included"),
    };

    // Includers are shown for every role, because they decide which resolution judges a config. A scheme file included
    // by another one would otherwise hide that; an included config's role already says it.
    let described: String = match (&file.role, file.included_by.as_slice()) {
      (_, []) => role,
      (LtxInventoryRole::Included, by) => format!("included by {}", by.join(", ")),
      (_, by) => format!("{role}, included by {}", by.join(", ")),
    };

    // The mark means that the config cannot be edited in place; it reads like a loose one.
    let archived: &str = if file.is_physical { "" } else { " [archived]" };

    if is_verbose {
      format!("{} - {described}{archived} ({})", file.path, file.source)
    } else {
      format!("{} - {described}{archived}", file.path)
    }
  }

  /// Formats the number of configs of each role.
  fn summarize(inventory: &LtxInventory) -> String {
    let mut entries: usize = 0;
    let mut included: usize = 0;
    let mut schemes: usize = 0;
    let mut attachments: usize = 0;
    let mut archived: usize = 0;

    for file in &inventory.files {
      match file.role {
        LtxInventoryRole::EntryPoint => entries += 1,
        LtxInventoryRole::Included => included += 1,
        LtxInventoryRole::SchemeFile => schemes += 1,
        LtxInventoryRole::Attachment => attachments += 1,
      }

      if !file.is_physical {
        archived += 1;
      }
    }

    format!(
      "{} configs: {entries} entry points, {included} included, {schemes} schemes, {attachments} attachments, \
       {archived} archived",
      inventory.files.len()
    )
  }
}
