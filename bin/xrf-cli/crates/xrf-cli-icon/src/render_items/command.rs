use std::path::PathBuf;
use std::time::Instant;

use clap::builder::PossibleValuesParser;
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{WrittenFiles, format_path};
use xrf_icon_renderer::{IconQuality, IconRenderConfig, ItemTree};
use xrf_item::Item;
use xrf_output::OutputOptions;

use crate::arguments::{IconPictureArguments, ItemRenderArguments, ItemSelection, ItemTreeArguments};
use crate::render_items::encoded_icon::EncodedIcon;
use crate::render_items::item_drawing::ItemDrawing;
use crate::render_items::planned_icon::PlannedIcon;
use crate::render_items::report::IconRenderItemsReport;
use crate::render_items::skipped_item::SkippedItem;

#[derive(Default)]
pub(crate) struct RenderItemsCommand;

impl GenericCommand for RenderItemsCommand {
  fn operation(&self) -> &'static str {
    "render-items"
  }

  fn input(&self) -> CommandInput {
    CommandInput::paths("Gamedata directory or installation whose items are drawn. Repeat to layer roots")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Draw the icons of a tree's items from their models, each into a file named after the item's section")
      .arg(
        Arg::new("dest")
          .help("Directory to write the icons into. The native game reads them from a tree's textures/ui/item_icons")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("format")
          .help("Format of the files: dds for the game, or png")
          .long("format")
          .default_value("dds")
          .value_parser(PossibleValuesParser::new(["dds", "png"])),
      )
      .arg(
        Arg::new("strict")
          .help("Write nothing if an item cannot be drawn, instead of skipping it")
          .long("strict")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("force")
          .help("Overwrite existing icons")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      );

    ItemTreeArguments::declare(ItemRenderArguments::declare(
      ItemSelection::declare(command),
      Some(IconQuality::DEFAULT_DENSITY),
    ))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let started_at: Instant = Instant::now();
    let output: OutputOptions = context.get_output().clone();
    let destination: &PathBuf = matches.get_one::<PathBuf>("dest").expect("Expected a destination");
    let format: &String = matches
      .get_one::<String>("format")
      .expect("Expected the format to default");
    let tree: ItemTree = ItemTreeArguments::open(matches)?;
    let selected: Vec<&Item> =
      ItemSelection::of(matches).select(&tree.list.items, |item| ItemRenderArguments::has_model(matches, item))?;

    // Read before anything is drawn, so an invalid section stops the run at once.
    let planned: Vec<PlannedIcon<'_>> = selected
      .iter()
      .filter_map(|item| {
        let render: XrfResult<IconRenderConfig> = ItemRenderArguments::read(matches, &tree, item).transpose()?;

        Some(render.map(|render| PlannedIcon {
          item,
          render,
          name: format!("{}.{format}", item.section),
        }))
      })
      .collect::<XrfResult<_>>()?;
    let quality: IconQuality = IconPictureArguments::get_quality(matches, IconQuality::DEFAULT_DENSITY);
    let kept: usize = selected.len() - planned.len();

    ItemRenderArguments::warn_of_unused(matches, selected.iter().copied(), &output);

    if kept > 0 {
      xrf_output::info!(
        output,
        "{kept} of the items keep the picture they have, as their configs say"
      );
    }

    if planned.is_empty() {
      return Err(XrfError::not_found("No item asked for is drawn from a model").into());
    }

    let written: WrittenFiles = WrittenFiles::new(destination).with_files(planned.iter().map(|it| it.name.as_str()));

    // Found here, since the icons are written only after all of them are drawn.
    written.ensure_writable()?;
    written.ensure_free(matches.get_flag("force"))?;

    xrf_output::info!(output, "Drawing the icons of {} items", planned.len());

    let ItemDrawing {
      rendered,
      skipped,
      icons,
    } = ItemDrawing::draw(&planned, &tree.files, quality, destination, &output)?;

    for SkippedItem { section, reason } in &skipped {
      xrf_output::warning!(output, "Skipped '{section}': {reason}");
    }

    let drawn: usize = rendered.len();
    let left: usize = skipped.len();
    let is_refused: bool = matches.get_flag("strict") && left > 0;

    if !is_refused {
      EncodedIcon::write_all(&icons)?;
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
