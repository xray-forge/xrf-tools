use std::path::{Path, PathBuf};

use clap::{Arg, ArgGroup, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{InputArgument, LtxDialectArgument};
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::ShellArgument;
use xrf_collections::HashSet;
use xrf_error::XrfError;
use xrf_fs::format_path;
use xrf_ltx::LtxDocumentSource;
use xrf_ltx_inspect::{
  LtxDeclaration, LtxDeclarationQuery, LtxDeclarationReader, LtxDeclarationSearch, LtxDeclarationStatement,
  LtxInventory, LtxInventoryReader,
};
use xrf_ltx_project::LtxProject;
use xrf_output::OutputOptions;

use super::report::LtxFindReport;
use crate::ltx_installation::LtxInstallation;
use crate::ltx_project_opening::LtxProjectOpening;

const SECTION_ARGUMENT: &str = "section";
const FIELD_ARGUMENT: &str = "field";
const VALUE_ARGUMENT: &str = "value";

#[derive(Default)]
pub(crate) struct FindCommand;

impl GenericCommand for FindCommand {
  fn operation(&self) -> &'static str {
    "find"
  }

  fn input(&self) -> CommandInput {
    LtxInstallation::input()
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[
      CommandExample {
        about: "Find where a section is declared",
        line: "xrf-cli ltx find ./gamedata/configs --section wpn_ak74",
      },
      CommandExample {
        about: "Find the fields with a value",
        line: "xrf-cli ltx find ./gamedata/configs --field ammo_class --value ammo_5.45x39_fmj",
      },
    ]
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about(
        "Find where a section or field is written, declared or patched, in every config of a project. A config that \
          does not parse may hold a match, so it is reported as not searched and the run fails",
      )
      .arg(
        Arg::new(SECTION_ARGUMENT)
          .help(
            "Section to find, without brackets or an operation prefix. Matches the whole name in any case, as the \
              engine lowercases section names",
          )
          .long(SECTION_ARGUMENT)
          .value_parser(Self::parse_section),
      )
      .arg(
        Arg::new(FIELD_ARGUMENT)
          .help("Field to find, without an operation prefix. Matches the whole name, case-sensitively")
          .long(FIELD_ARGUMENT)
          .value_parser(Self::parse_field),
      )
      .arg(
        Arg::new(VALUE_ARGUMENT)
          .help("Text a written value must contain, case-sensitively")
          .long(VALUE_ARGUMENT)
          .value_parser(value_parser!(String)),
      )
      .group(
        ArgGroup::new("query")
          .args([SECTION_ARGUMENT, FIELD_ARGUMENT, VALUE_ARGUMENT])
          .required(true)
          .multiple(true),
      );

    LtxDialectArgument::declare(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);

    let output: OutputOptions = context.get_output().clone();

    xrf_output::heading!(output, "Find path: {}", format_path(path));

    let project: LtxProject = LtxProjectOpening::open(path, matches, &output)?;
    let source = project.document_source();
    let inventory: LtxInventory = LtxInventoryReader::new(&project, &source as &dyn LtxDocumentSource).read()?;

    let query: LtxDeclarationQuery = LtxDeclarationQuery {
      section: matches.get_one::<String>(SECTION_ARGUMENT).cloned(),
      field: matches.get_one::<String>(FIELD_ARGUMENT).cloned(),
      value: matches.get_one::<String>(VALUE_ARGUMENT).cloned(),
      is_section_case_folded: project.get_dialect().is_folding_section_names(),
    };
    let search: LtxDeclarationSearch =
      LtxDeclarationReader::new(&inventory, &source as &dyn LtxDocumentSource).search(&query)?;

    for declaration in &search.declarations {
      xrf_output::info!(output, "{}", Self::describe(declaration, context.is_verbose()));
    }

    for unreadable in &search.unreadable {
      xrf_output::warning!(
        output,
        "Not searched, {} does not parse at line {}, column {}: {}",
        unreadable.path,
        unreadable.error.line,
        unreadable.error.column,
        unreadable.error.message
      );
    }

    let patches: usize = search.declarations.iter().filter(|it| it.is_patch).count();
    let is_dltx: bool = LtxDialectArgument::is_dltx(matches);

    // Patches are listed under standard LTX too, so the warning says that it refuses their configs.
    if patches > 0 && !is_dltx {
      xrf_output::warning!(
        output,
        "{patches} statement(s) are written as DLTX patches, which standard LTX refuses; rerun with --dltx"
      );
    }

    xrf_output::success!(output, "{}", Self::summarize(&search, patches));

    // A match shows where a section is written, not its resolved values, so name the command that resolves them.
    if let Some(section) = &query.section
      && !search.declarations.is_empty()
    {
      xrf_output::info!(output, "{}", Self::resolution_hint(path, section, is_dltx));
    }

    let dialect: &str = project.get_dialect().get_name();

    context.set_result(|| LtxFindReport::new(dialect, &search))?;

    // A config that does not parse may hold a match, so the run fails instead of reporting nothing found.
    if !search.unreadable.is_empty() {
      return Err(
        XrfError::invalid(format!(
          "The search is incomplete: {} config(s) do not parse",
          search.unreadable.len()
        ))
        .into(),
      );
    }

    Ok(())
  }
}

impl FindCommand {
  /// Header prefixes outside the brackets, longest first so `!!` is not read as `!`.
  const SECTION_PREFIXES: [&'static str; 4] = ["!!", "!", "@", ""];

  /// Prefixes the parser removes from every field line, in every dialect.
  const FIELD_PREFIXES: [char; 3] = ['!', '>', '<'];

  /// Parses a `--section` query, refusing one written as a header.
  ///
  /// Recorded names carry no brackets or operation prefix, so `[wpn_ak74]` would never match.
  fn parse_section(value: &str) -> Result<String, String> {
    let is_header = Self::SECTION_PREFIXES.iter().any(|prefix| {
      value
        .strip_prefix(prefix)
        .is_some_and(|rest| rest.starts_with('[') && rest.ends_with(']'))
    });

    if is_header {
      return Err(format!(
        "'{value}' is written as a header; pass the section name alone, without brackets or prefix"
      ));
    }

    Ok(String::from(value))
  }

  /// Parses a `--field` query, refusing an operation prefix, which no recorded field name starts with.
  fn parse_field(value: &str) -> Result<String, String> {
    if value.starts_with(Self::FIELD_PREFIXES) {
      return Err(format!(
        "'{value}' starts with an operation prefix; pass the field name alone, and every operation on it is found"
      ));
    }

    Ok(String::from(value))
  }

  /// Formats one statement as a line: its location, its text, and whether it declares or patches.
  fn describe(declaration: &LtxDeclaration, is_verbose: bool) -> String {
    let header: String = declaration
      .section
      .as_ref()
      .map(|section| format!("{}[{section}]", declaration.section_operation))
      .unwrap_or_default();

    let statement: String = match &declaration.statement {
      LtxDeclarationStatement::Section { parents } if parents.is_empty() => header,
      LtxDeclarationStatement::Section { parents } => format!("{header}:{}", parents.join(", ")),
      LtxDeclarationStatement::Field { name, operation, value } => {
        let field: String = match value {
          Some(value) => format!("{operation}{name} = {value}"),
          None => format!("{operation}{name}"),
        };

        // A key before the first header belongs to no section, so it is shown alone.
        if header.is_empty() {
          field
        } else {
          format!("{header} {field}")
        }
      }
    };

    let kind: &str = if declaration.is_patch { "patch" } else { "declaration" };

    // Only the mark tells an archived config, which cannot be edited in place; `ltx list` marks it the same way.
    let archived: &str = if declaration.is_physical { "" } else { " [archived]" };

    if is_verbose {
      format!(
        "{}:{} {statement} - {kind}{archived} ({})",
        declaration.path, declaration.line, declaration.source
      )
    } else {
      format!(
        "{}:{} {statement} - {kind}{archived}",
        declaration.path, declaration.line
      )
    }
  }

  /// Returns the `ltx inspect` command line that resolves `section`, with its path quoted for a shell.
  pub(super) fn resolution_hint(path: &Path, section: &str, is_dltx: bool) -> String {
    let path: String = format_path(path).to_string();

    format!(
      "Resolved values: ltx inspect {}{} --section {section}",
      ShellArgument::quote(&path),
      if is_dltx { " --dltx" } else { "" }
    )
  }

  /// Formats the totals of statements, configs, declarations and patches.
  fn summarize(search: &LtxDeclarationSearch, patches: usize) -> String {
    let configs: HashSet<&str> = search
      .declarations
      .iter()
      .map(|declaration| declaration.path.as_str())
      .collect();

    format!(
      "Found {} statement(s) in {} config(s): {} declaration(s), {patches} patch(es)",
      search.declarations.len(),
      configs.len(),
      search.declarations.len() - patches
    )
  }
}
