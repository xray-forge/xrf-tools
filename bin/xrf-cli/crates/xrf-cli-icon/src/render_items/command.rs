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
use xrf_icon_renderer::{IconModel, IconPicture, IconRenderConfig, ModelFiles, ModelRest, OffscreenRenderer};
use xrf_item::{Item, ItemIconRender, ItemList};
use xrf_job::JobScope;
use xrf_ltx::{Ltx, LtxResolution};
use xrf_output::OutputOptions;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XrayRoots, XraySearch, XrayVfsHost};

use crate::arguments::{IconPictureArguments, IconViewArguments};
use crate::icon_rendering::IconRendering;
use crate::render_items::item_selection::ItemSelection;
use crate::render_items::report::IconRenderItemsReport;
use crate::render_items::skipped_item::SkippedItem;

#[derive(Default)]
pub(crate) struct RenderItemsCommand;

impl RenderItemsCommand {
  /// How `item` is drawn: as the flags given say, then as the configs `ltx` do where they are asked, then as its
  /// category is; `None` where those configs keep it from being drawn.
  fn read_render(
    matches: &ArgMatches,
    ltx: &Ltx,
    search: &XraySearch,
    item: &Item,
  ) -> XrfResult<Option<IconRenderConfig>> {
    let find_rest = |path: &XrayLogicalPath| ModelRest::find(path, search);
    let config: Option<IconRenderConfig> = if matches.get_flag("use-config") {
      IconRenderConfig::read_item(ltx, item, &find_rest)?
    } else {
      Some(IconRenderConfig::of_item(item, &find_rest))
    };
    let Some(mut config) = config else {
      return Ok(None);
    };

    IconViewArguments::apply(matches, &mut config.view);
    IconPictureArguments::apply(matches, &mut config)?;

    Ok(Some(config))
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
        Arg::new("use-config")
          .help(
            "Draw each item as the section its configs name (inv_icon_render) says and leave out those saying none, as \
             the native game does; the flags given still come first",
          )
          .long("use-config")
          .action(ArgAction::SetTrue),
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
      IconViewArguments::declare(IconPictureArguments::declare(ItemSelection::declare(command)), None),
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
    let configs: Arc<LtxResolution> = ItemList::read_configs(
      files.get_search(),
      files.get_roots().describe(),
      LtxDialectArgument::of(matches),
    )?;
    let is_configured: bool = matches.get_flag("use-config");
    let items: Vec<Item> = ItemList::of_configs(&configs.ltx, files.get_search())?.items;
    let selected: Vec<&Item> = ItemSelection::of(matches).select(&items, |item| {
      item.visual.is_some() || is_configured && matches!(item.icon_render, ItemIconRender::Section { .. })
    })?;

    // Read before anything is drawn, so a section that is wrong stops the run at once.
    let renders: Vec<(&Item, IconRenderConfig)> = selected
      .iter()
      .filter_map(|item| {
        Self::read_render(matches, &configs.ltx, files.get_search(), item)
          .transpose()
          .map(|render| render.map(|render| (*item, render)))
      })
      .collect::<XrfResult<_>>()?;
    let density: u32 = IconPictureArguments::get_density(matches);
    let kept: usize = selected.len() - renders.len();
    let described: usize = selected
      .iter()
      .filter(|item| item.icon_render != ItemIconRender::Category)
      .count();

    if described > 0 && !is_configured {
      xrf_output::warning!(
        output,
        "{described} of the items say how the game draws them, or that it does not, left aside without --use-config"
      );
    }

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

    let mut renderer: OffscreenRenderer = IconRendering::start(&files)?;
    let icons: StagedBatch = StagedBatch::default();
    let working: JobScope = CliJob::for_output(&output).enter("Drawing icons", Some(renders.len() as u64));
    let mut rendered: Vec<String> = Vec::new();
    let mut skipped: Vec<SkippedItem> = Vec::new();

    create_dir_all(destination)?;

    for ((item, render), name) in renders.into_iter().zip(names) {
      let drawn: XrfResult<RgbaImage> = IconModel::read_item(item, &render, &files).and_then(|model| {
        renderer
          .get_icons()
          .render(&model, &render.to_settings(density), item.icon.cells)
      });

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
