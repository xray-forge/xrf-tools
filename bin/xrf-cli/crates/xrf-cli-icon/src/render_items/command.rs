use std::fs::create_dir_all;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use clap::builder::PossibleValuesParser;
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use image::RgbaImage;
use xrf_cli_core::arguments::{InputArgument, LtxDialectArgument, XrayRootsArguments};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedBatch, WrittenFiles, format_path};
use xrf_icon_renderer::{IconModel, IconPicture, IconSettings, IconView, ModelFiles, OffscreenRenderer};
use xrf_item::{Item, ItemList};
use xrf_job::JobScope;
use xrf_output::OutputOptions;
use xrf_vfs::{XrayMountMode, XrayRoots, XrayVfsHost};

use crate::arguments::IconPictureArguments;
use crate::icon_rendering::IconRendering;
use crate::render_items::item_selection::ItemSelection;
use crate::render_items::report::IconRenderItemsReport;
use crate::render_items::skipped_item::SkippedItem;

#[derive(Default)]
pub(crate) struct RenderItemsCommand;

impl GenericCommand for RenderItemsCommand {
  fn operation(&self) -> &'static str {
    "render-items"
  }

  fn input(&self) -> CommandInput {
    CommandInput::paths("Root whose items are drawn: a gamedata directory or an installation; repeat to layer roots")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Draw the icons of a tree's items from their models, each into the file of its section's name")
      .arg(
        Arg::new("dest")
          .help(
            "Directory the icons are written to; textures/ui/item_icons of a tree is where the native game reads them",
          )
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("format")
          .help("Files to write: dds textures, as the game reads, or png pictures")
          .long("format")
          .default_value("dds")
          .value_parser(PossibleValuesParser::new(["dds", "png"])),
      )
      .arg(
        Arg::new("strict")
          .help("Write nothing where an item cannot be drawn, rather than skip it")
          .long("strict")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("force")
          .help("Replace the icons that exist")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      );

    LtxDialectArgument::declare(XrayRootsArguments::declare_source(
      IconPictureArguments::declare(ItemSelection::declare(command)),
      XrayMountMode::ContainingInstallation,
    ))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let started_at: Instant = Instant::now();
    let output: OutputOptions = context.get_output().clone();
    let destination: &PathBuf = matches.get_one::<PathBuf>("dest").expect("Expected a destination");
    let format: &String = matches
      .get_one::<String>("format")
      .expect("Expected the format to default");
    let files: ModelFiles = ModelFiles::open(
      Arc::new(XrayVfsHost::default()),
      XrayRoots::from_paths(
        InputArgument::list_of(matches).into_iter().cloned(),
        XrayRootsArguments::source_of(matches)?,
      ),
    )?;
    let items: Vec<Item> = ItemList::read(
      files.get_search(),
      files.get_roots().describe(),
      LtxDialectArgument::of(matches),
    )?
    .items;
    let selected: Vec<&Item> = ItemSelection::of(matches).select(&items)?;

    if selected.is_empty() {
      return Err(XrfError::not_found("No item asked for names a model to draw").into());
    }

    let names: Vec<String> = selected
      .iter()
      .map(|item| format!("{}.{format}", item.section))
      .collect();

    WrittenFiles::new(destination)
      .with_files(names.iter().map(String::as_str))
      .ensure_free(matches.get_flag("force"))?;

    xrf_output::info!(output, "Drawing the icons of {} items", selected.len());

    let mut renderer: OffscreenRenderer = IconRendering::start(&files)?;
    let icons: StagedBatch = StagedBatch::default();
    let working: JobScope = CliJob::for_output(&output).enter("Drawing icons", Some(selected.len() as u64));
    let mut rendered: Vec<String> = Vec::new();
    let mut skipped: Vec<SkippedItem> = Vec::new();

    create_dir_all(destination)?;

    for (item, name) in selected.into_iter().zip(names) {
      let settings: IconSettings = IconPictureArguments::of(matches, IconView::of_category(item.category));
      let drawn: XrfResult<RgbaImage> = IconModel::read_item(item, &files)
        .and_then(|model| renderer.get_icons().render(&model, &settings, item.icon.cells));

      working.advance();

      match drawn {
        Ok(icon) => {
          let path: PathBuf = destination.join(name);

          icons.stage(&path, &IconPicture::encode(&icon, &path)?)?;
          rendered.push(item.section.clone());
        }
        // The renderer failing is no item's fault: every other would wait on it in turn.
        Err(error @ XrfError::Internal { .. }) => return Err(error.into()),
        Err(error) => skipped.push(SkippedItem {
          section: item.section.clone(),
          reason: error.to_string(),
        }),
      }
    }

    for SkippedItem { section, reason } in &skipped {
      xrf_output::warning!(output, "Skipped '{section}': {reason}");
    }

    let drawn: usize = rendered.len();
    let left: usize = skipped.len();
    let is_refused: bool = matches.get_flag("strict") && left > 0;

    if !is_refused {
      icons.publish()?;
    }

    context.set_result(|| {
      IconRenderItemsReport::new(destination, if is_refused { Vec::new() } else { rendered }, skipped)
    })?;

    if is_refused {
      return Err(XrfError::invalid(format!("{left} items could not be drawn, so no icon was written")).into());
    }

    xrf_output::success!(
      output,
      "Drew {drawn} icons into {} in {}, {left} items skipped",
      format_path(destination),
      xrf_units::format_duration(started_at.elapsed())
    );

    Ok(())
  }
}
