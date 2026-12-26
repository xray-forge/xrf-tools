use clap::{Arg, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::XrayRootsArguments;
use xrf_cli_core::command::CommandInput;
use xrf_dialog::{DialogListedFiles, DialogProject, DialogProjectLayout, DialogTextLanguage};
use xrf_error::XrfResult;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_vfs::{XrayRoots, XraySearch};

/// Opens the dialog project of a command from its roots, prefix and `--language`.
pub(crate) struct DialogProjectOpening;

impl DialogProjectOpening {
  const LANGUAGE: &'static str = "language";
  /// Directory of the game's configs, `system.ltx` among them.
  const CONFIGS_DIRECTORY: &'static str = "configs";

  /// Returns the input shared by the dialog commands: the roots to read.
  pub(crate) fn input() -> CommandInput {
    CommandInput::roots(
      "Root with dialog XML. Repeat to layer roots, highest priority first",
      "Logical subtree to limit the run to, such as configs\\gameplay",
    )
  }

  /// Declares `--language` on a `command` that shows phrase lines.
  pub(crate) fn declare_language(command: Command) -> Command {
    command.arg(
      Arg::new(Self::LANGUAGE)
        .help("Language of the shown phrases, such as rus or eng. The first language of the tree by default")
        .long(Self::LANGUAGE)
        .value_parser(value_parser!(String)),
    )
  }

  /// Opens the project under the command's roots and prefix, laid out as shipped gamedata.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted or hold no dialog files under the prefix.
  pub(crate) fn open(matches: &ArgMatches) -> XrfResult<DialogProject> {
    DialogProject::open(&XrayRootsArguments::of(matches)?, &Self::parse_layout(matches))
  }

  /// Opens the project as the engine loads it, from the dialog and partner files `configs\system.ltx` lists.
  ///
  /// Without a `system.ltx`, or when it lists none, every file named as a dialog or partner file is read.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted, `system.ltx` does not resolve, or a tree without its lists
  /// holds no dialog files under the prefix.
  pub(crate) fn open_listed(matches: &ArgMatches) -> XrfResult<DialogProject> {
    let roots: XrayRoots = XrayRootsArguments::of(matches)?;
    let layout: DialogProjectLayout = Self::parse_layout(matches);
    let search: XraySearch = roots.to_search_plan()?.open()?;

    match Self::read_listed(&roots, &search)? {
      Some(listed) => Ok(DialogProject::from_listed(search, &roots, &layout, &listed)),
      None => DialogProject::from_search(search, &roots, &layout),
    }
  }

  /// Reads the lists in `configs\system.ltx`, or returns `None` when the tree has no `system.ltx` or it lists nothing.
  fn read_listed(roots: &XrayRoots, search: &XraySearch) -> XrfResult<Option<DialogListedFiles>> {
    let configs: LtxProject = LtxProject::open_lean_at_search_opt(
      roots.describe(),
      search,
      Some(Self::CONFIGS_DIRECTORY),
      LtxProjectOptions::default(),
    )?;

    if search.find(configs.system_ltx_path()?.as_str())?.is_none() {
      return Ok(None);
    }

    Ok(DialogListedFiles::from_system_ltx(&configs.system_ltx()?.ltx))
  }

  /// Opens the project as [`Self::open`] does, without its text, for a command that reports only keys.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted or hold no dialog files under the prefix.
  pub(crate) fn open_keys(matches: &ArgMatches) -> XrfResult<DialogProject> {
    let layout: DialogProjectLayout = DialogProjectLayout {
      is_text_skipped: true,
      ..Self::parse_layout(matches)
    };

    DialogProject::open(&XrayRootsArguments::of(matches)?, &layout)
  }

  /// Returns the language given with `--language`, if any.
  pub(crate) fn language_of(matches: &ArgMatches) -> Option<&str> {
    matches.get_one::<String>(Self::LANGUAGE).map(String::as_str)
  }

  /// Returns the text to show lines from, in the requested language or else the project's first.
  ///
  /// `None` means the tree holds no text in that language, so phrases show only their keys.
  pub(crate) fn text_of<'a>(matches: &'a ArgMatches, project: &'a DialogProject) -> Option<DialogTextLanguage<'a>> {
    Self::language_of(matches)
      .or_else(|| project.get_text().get_default_language())
      .and_then(|language| project.get_text().in_language(language))
  }

  /// Reads the layout of shipped gamedata with the command's prefix.
  fn parse_layout(matches: &ArgMatches) -> DialogProjectLayout {
    DialogProjectLayout {
      dialogs_prefix: XrayRootsArguments::prefix_of(matches).map(str::to_owned),
      ..DialogProjectLayout::default()
    }
  }
}
