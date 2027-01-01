use std::path::PathBuf;
use std::time::Instant;

use clap::builder::PossibleValuesParser;
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{WrittenFiles, format_path};
use xrf_icon_renderer::{IconQuality, IconRenderConfig, ItemTree};
use xrf_image::RgbaImage;
use xrf_item::Item;
use xrf_job::JobScope;
use xrf_job::parallel::join;
use xrf_output::OutputOptions;

use crate::arguments::{IconPictureArguments, ItemRenderArguments, ItemSelection, ItemTreeArguments};
use crate::icon_rendering::IconRendering;
use crate::render_items::encoded_icon::EncodedIcon;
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
    let renders: Vec<(&Item, IconRenderConfig)> = selected
      .iter()
      .filter_map(|item| {
        ItemRenderArguments::read(matches, &tree, item)
          .transpose()
          .map(|render| render.map(|render| (*item, render)))
      })
      .collect::<XrfResult<_>>()?;
    let quality: IconQuality = IconPictureArguments::get_quality(matches, IconQuality::DEFAULT_DENSITY);
    let kept: usize = selected.len() - renders.len();

    ItemRenderArguments::warn_of_unused(matches, selected.iter().copied(), &output);

    if kept > 0 {
      xrf_output::info!(
        output,
        "{kept} of the items keep the picture they have, as their configs say"
      );
    }

    if renders.is_empty() {
      return Err(XrfError::not_found("No item asked for is drawn from a model").into());
    }

    let names: Vec<String> = renders
      .iter()
      .map(|(item, _)| format!("{}.{format}", item.section))
      .collect();

    // Found here, since the icons are written only after all of them are drawn.
    if destination.is_file() {
      return Err(XrfError::invalid(format!("{} is a file, not a directory", format_path(destination))).into());
    }

    WrittenFiles::new(destination)
      .with_files(names.iter().map(String::as_str))
      .ensure_free(matches.get_flag("force"))?;

    xrf_output::info!(output, "Drawing the icons of {} items", renders.len());

    let mut rendering: IconRendering = IconRendering::start(&tree.files)?;
    let working: JobScope = CliJob::for_output(&output).enter("Drawing icons", Some(renders.len() as u64));
    let mut rendered: Vec<String> = Vec::new();
    let mut skipped: Vec<SkippedItem> = Vec::new();
    // The last icon is encoded while the next one is drawn, so the renderer never waits for an encode.
    let mut last: Option<(PathBuf, RgbaImage)> = None;
    // Held until all are drawn, so that a refused run leaves no directory either.
    let mut encoded: Vec<EncodedIcon> = Vec::with_capacity(renders.len());

    for ((item, render), name) in renders.into_iter().zip(names) {
      let before: Option<(PathBuf, RgbaImage)> = last.take();
      let (drawn, before): (XrfResult<RgbaImage>, XrfResult<Option<EncodedIcon>>) = join(
        || rendering.get_icons().render_item(item, &render, quality, &tree.files),
        || before.map(|(path, icon)| EncodedIcon::new(path, &icon)).transpose(),
      );

      encoded.extend(before?);
      working.advance();

      match drawn {
        Ok(icon) => {
          last = Some((destination.join(name), icon));
          rendered.push(item.section.clone());
        }
        // A renderer failure is not the item's fault and would fail every other item too.
        Err(error @ XrfError::Internal { .. }) => return Err(error.into()),
        Err(error) => skipped.push(SkippedItem {
          section: item.section.clone(),
          reason: error.to_string(),
        }),
      }
    }

    if let Some((path, icon)) = last {
      encoded.push(EncodedIcon::new(path, &icon)?);
    }

    for SkippedItem { section, reason } in &skipped {
      xrf_output::warning!(output, "Skipped '{section}': {reason}");
    }

    let drawn: usize = rendered.len();
    let left: usize = skipped.len();
    let is_refused: bool = matches.get_flag("strict") && left > 0;

    if !is_refused {
      EncodedIcon::write_all(&encoded)?;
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
