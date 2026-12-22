use std::path::{Path, PathBuf};
use std::time::Instant;

use clap::builder::PossibleValuesParser;
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use image::RgbaImage;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedBatch, WrittenFiles, create_dir_all, format_path};
use xrf_icon_renderer::{IconPicture, IconQuality, IconRenderConfig, ItemTree, OffscreenRenderer};
use xrf_item::Item;
use xrf_job::JobScope;
use xrf_job::parallel::join;
use xrf_output::OutputOptions;

use crate::arguments::{IconPictureArguments, ItemRenderArguments, ItemSelection, ItemTreeArguments};
use crate::icon_rendering::IconRendering;
use crate::render_items::report::IconRenderItemsReport;
use crate::render_items::skipped_item::SkippedItem;

#[derive(Default)]
pub(crate) struct RenderItemsCommand;

impl RenderItemsCommand {
  /// Encodes `icon` as the file `path` names and stages it among `icons`.
  fn stage(icons: &StagedBatch, path: &Path, icon: &RgbaImage) -> XrfResult {
    icons.stage(path, &IconPicture::encode(icon, path)?)?;

    Ok(())
  }
}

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

    // Read before anything is drawn, so a section that is wrong stops the run at once.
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

    WrittenFiles::new(destination)
      .with_files(names.iter().map(String::as_str))
      .ensure_free(matches.get_flag("force"))?;

    xrf_output::info!(output, "Drawing the icons of {} items", renders.len());

    let mut renderer: OffscreenRenderer = IconRendering::start(&tree.files)?;
    let icons: StagedBatch = StagedBatch::default();
    let working: JobScope = CliJob::for_output(&output).enter("Drawing icons", Some(renders.len() as u64));
    let mut rendered: Vec<String> = Vec::new();
    let mut skipped: Vec<SkippedItem> = Vec::new();
    // The last icon drawn, staged while the next one is, so the renderer never waits for an encode.
    let mut last: Option<(PathBuf, RgbaImage)> = None;

    create_dir_all(destination)?;

    for ((item, render), name) in renders.into_iter().zip(names) {
      let before: Option<(PathBuf, RgbaImage)> = last.take();
      let (drawn, staged): (XrfResult<RgbaImage>, XrfResult) = join(
        || renderer.get_icons().render_item(item, &render, quality, &tree.files),
        || before.map_or(Ok(()), |(path, icon)| Self::stage(&icons, &path, &icon)),
      );

      staged?;
      working.advance();

      match drawn {
        Ok(icon) => {
          last = Some((destination.join(name), icon));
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

    if let Some((path, icon)) = last {
      Self::stage(&icons, &path, &icon)?;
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
