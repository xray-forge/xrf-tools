use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use image::RgbaImage;
use xrf_cli_core::arguments::{InputArgument, XrayRootsArguments};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_error::XrfError;
use xrf_fs::{StagedFile, WrittenFiles, format_path};
use xrf_icon_renderer::{
  IconModel, IconPicture, IconQuality, IconRenderConfig, IconSettings, IconView, ModelFiles, OffscreenRenderer,
  SceneModel,
};
use xrf_item::ItemCells;
use xrf_ogf::OgfFile;
use xrf_output::OutputOptions;
use xrf_vfs::{XrayMountMode, XrayRoots, XrayVfsHost};

use crate::arguments::{IconPictureArguments, IconViewArguments};
use crate::icon_rendering::IconRendering;
use crate::render::report::IconRenderReport;

#[derive(Default)]
pub(crate) struct RenderCommand;

impl RenderCommand {
  /// The most cells an icon takes each way: past any item, and short of what a texture can be.
  const MOST_CELLS: i64 = 16;

  fn create_cells(name: &'static str, help: &'static str) -> Arg {
    Arg::new(name)
      .help(help)
      .long(name)
      .required(true)
      .value_parser(value_parser!(u32).range(1..=Self::MOST_CELLS))
  }
}

impl GenericCommand for RenderCommand {
  fn operation(&self) -> &'static str {
    "render"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Model (.ogf) to draw")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Draw a model as an inventory icon, alone on a transparent background")
      .arg(
        Arg::new("dest")
          .help("Picture to write: a BC7 texture where it is named .dds, else a .png")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("gamedata")
          .help("Root the model's textures are read from; by default the installation holding the model")
          .long("gamedata")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(Self::create_cells("columns", "Inventory cells the icon takes across"))
      .arg(Self::create_cells("rows", "Inventory cells the icon takes down"))
      .arg(
        Arg::new("hide-bone")
          .help("Bone of the model left out, with all that hangs from it; repeat for each")
          .long("hide-bone")
          .action(ArgAction::Append),
      )
      .arg(
        Arg::new("force")
          .help("Replace the picture where it exists")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      );

    XrayRootsArguments::declare_source(
      IconViewArguments::declare(
        IconPictureArguments::declare(command, Some(IconQuality::DEFAULT_DENSITY)),
        Some(IconView::default()),
      ),
      XrayMountMode::ContainingInstallation,
    )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let started_at: Instant = Instant::now();
    let output: OutputOptions = context.get_output().clone();
    let source: &PathBuf = InputArgument::of(matches);
    let destination: &PathBuf = matches.get_one::<PathBuf>("dest").expect("Expected a destination");
    let mut config: IconRenderConfig = IconRenderConfig::from(IconView::default());

    config.hidden_bones = matches
      .get_many::<String>("hide-bone")
      .unwrap_or_default()
      .cloned()
      .collect();
    IconViewArguments::apply(matches, &mut config.view);
    IconPictureArguments::apply(matches, &mut config)?;

    if config.visual.is_some() {
      return Err(XrfError::invalid("The model drawn is the one given, so no visual is set").into());
    }

    let cells: ItemCells = ItemCells {
      columns: *matches.get_one::<u32>("columns").expect("Expected the columns"),
      rows: *matches.get_one::<u32>("rows").expect("Expected the rows"),
    };

    if !IconPicture::is_supported(destination) {
      return Err(
        XrfError::invalid(format!(
          "An icon is written as .dds or .png, not '{}'",
          format_path(destination)
        ))
        .into(),
      );
    }

    WrittenFiles::of_path(destination).ensure_free(matches.get_flag("force"))?;

    let files: ModelFiles = ModelFiles::open(
      Arc::new(XrayVfsHost::default()),
      XrayRoots::from_paths(
        matches.get_one::<PathBuf>("gamedata").cloned(),
        XrayRootsArguments::source_of(matches)?,
      )
      .centred_on(Some(source)),
    )?;
    let model: Arc<SceneModel> = Arc::new(SceneModel::of_file(
      &format_path(source).to_string(),
      &OgfFile::read_from_path(source)?,
      files.get_search(),
      files.get_roots(),
    ));

    model.require_bones(&config.hidden_bones)?;

    let model: IconModel = IconModel::new(model, Arc::clone(files.get_vfs()), |bone| {
      config.hidden_bones.iter().any(|it| it == bone)
    })?;
    let settings: IconSettings =
      config.to_settings(IconPictureArguments::get_quality(matches, IconQuality::DEFAULT_DENSITY));
    let mut renderer: OffscreenRenderer = IconRendering::start(&files)?;
    let icon: RgbaImage = renderer.get_icons().render(&model, &settings, cells)?;

    StagedFile::write_creating_directories(destination, &IconPicture::encode(&icon, destination)?)?;
    context.set_result(|| IconRenderReport::new(source, destination, icon.dimensions()))?;

    xrf_output::success!(
      output,
      "Drew {} as {} ({}x{}) in {}",
      format_path(source),
      format_path(destination),
      icon.width(),
      icon.height(),
      xrf_units::format_duration(started_at.elapsed())
    );

    Ok(())
  }
}
