use std::path::{Path, PathBuf};
use std::time::Instant;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use image::RgbaImage;
use xrf_cli_core::arguments::{LtxDialectArgument, XrayRootsArguments};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{StagedFile, WrittenFiles, format_path};
use xrf_icon_renderer::{IconModel, IconPicture, IconRenderConfig, OffscreenRenderer};
use xrf_item::{Item, ItemIconSheet, VANILLA_ICON_CELL_SIZE};
use xrf_output::OutputOptions;
use xrf_sprite::{
  EquipmentSheet, EquipmentSheetComposer, EquipmentSheetSlot, ItemIconPictures, SheetSlotContent, ShownPictureSource,
  SlotKeptReason,
};
use xrf_texture::ImageFileWriter;
use xrf_vfs::XrayMountMode;

use crate::arguments::{IconPictureArguments, ItemRenderArguments, ItemSelection};
use crate::icon_rendering::IconRendering;
use crate::item_tree::ItemTree;
use crate::render_sheet::report::IconRenderSheetReport;

#[derive(Default)]
pub(crate) struct RenderSheetCommand;

impl RenderSheetCommand {
  /// `sheet` as the file `path` names: a PNG, or the texture a sheet is.
  fn encode(sheet: &RgbaImage, path: &Path) -> XrfResult<Vec<u8>> {
    if XrayExtension::Dds.matches_path(path) {
      ImageFileWriter::encode_dds(sheet, EquipmentSheet::FORMAT, ImageFileWriter::UI_MIPMAPS)?.write_to_bytes()
    } else {
      IconPicture::encode_png(sheet)
    }
  }

  /// How each of `items` that a model draws is drawn, by section. All are read before anything is drawn, so a section
  /// that is wrong stops the run at once.
  fn read_renders<'a>(
    matches: &ArgMatches,
    tree: &ItemTree,
    items: &[&'a Item],
  ) -> XrfResult<HashMap<&'a str, IconRenderConfig>> {
    let mut renders: HashMap<&str, IconRenderConfig> = HashMap::default();

    for item in items {
      if let Some(render) = ItemRenderArguments::read(matches, tree, item)? {
        renders.insert(&item.section, render);
      }
    }

    Ok(renders)
  }

  /// Prints what of `sheet` is not as its items' configs would have it; answers how many pictures could not be had.
  fn print_notices(sheet: &EquipmentSheet, output: &OutputOptions) -> usize {
    let mut failed: usize = 0;

    for picture in &sheet.pictures {
      match &picture.content {
        SheetSlotContent::Shown { section, unlike, .. } if !unlike.is_empty() => xrf_output::warning!(
          output,
          "The slot of '{section}' shows it for {} too, whose own pictures differ",
          unlike.join(", ")
        ),
        SheetSlotContent::Kept {
          reason: SlotKeptReason::Disputed,
          ..
        } => xrf_output::warning!(
          output,
          "Kept what the slot of {} showed, as their models differ",
          picture.sections.join(", ")
        ),
        SheetSlotContent::Kept {
          reason: SlotKeptReason::Failed { section, error },
          ..
        } => {
          failed += 1;
          xrf_output::warning!(
            output,
            "Kept what the slot of '{section}' showed, as its picture failed: {error}"
          );
        }
        SheetSlotContent::Shown { .. } | SheetSlotContent::Kept { .. } => {}
      }
    }

    failed
  }

  /// Prints how many slots of `sheet` show what.
  fn print_counts(sheet: &EquipmentSheet, output: &OutputOptions) {
    let print = |origin: &str, is_counted: &dyn Fn(&SheetSlotContent) -> bool| {
      let count: usize = sheet.pictures.iter().filter(|it| is_counted(&it.content)).count();

      if count > 0 {
        xrf_output::info!(output, "{count} slots {origin}");
      }
    };
    let is_from = |content: &SheetSlotContent, origin: ShownPictureSource| match content {
      SheetSlotContent::Shown { source, .. } => *source == origin,
      SheetSlotContent::Kept { .. } => false,
    };

    print("drawn from models", &|it| is_from(it, ShownPictureSource::Model));
    print("rendered before", &|it| is_from(it, ShownPictureSource::Rendered));
    print("of files their items name", &|it| is_from(it, ShownPictureSource::File));
    print("kept from the sheet there was", &|it| {
      matches!(it, SheetSlotContent::Kept { is_blank: false, .. })
    });
    print("empty", &|it| {
      matches!(it, SheetSlotContent::Kept { is_blank: true, .. })
    });
  }
}

impl GenericCommand for RenderSheetCommand {
  fn operation(&self) -> &'static str {
    "render-sheet"
  }

  fn input(&self) -> CommandInput {
    CommandInput::paths("Root whose sheet is made: a gamedata directory or an installation; repeat to layer roots")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Make the inventory sheet of a tree, its items drawn from their models in the cells its configs give them")
      .arg(
        Arg::new("dest")
          .help(
            "Sheet to write, a .dds or a .png; textures/ui/ui_icon_equipment.dds of a tree is where engines read it",
          )
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("strict")
          .help("Write nothing where an item's picture cannot be had, rather than keep what its slot showed")
          .long("strict")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("force")
          .help("Replace the sheet where it exists")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      );

    LtxDialectArgument::declare(XrayRootsArguments::declare_source(
      ItemRenderArguments::declare(ItemSelection::declare(command), None),
      XrayMountMode::ContainingInstallation,
    ))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let started_at: Instant = Instant::now();
    let output: OutputOptions = context.get_output().clone();
    let destination: &PathBuf = matches.get_one::<PathBuf>("dest").expect("Expected a destination");

    if !IconPicture::is_supported(destination) {
      return Err(
        XrfError::invalid(format!(
          "A sheet is written as .dds or .png, not '{}'",
          format_path(destination)
        ))
        .into(),
      );
    }

    WrittenFiles::of_path(destination).ensure_free(matches.get_flag("force"))?;

    let tree: ItemTree = ItemTree::open(matches)?;
    let layout: ItemIconSheet = ItemIconSheet {
      cell_size: tree.list.cell_size,
    };
    let density: u32 = IconPictureArguments::get_density(matches, layout.cell_size);
    let slots: Vec<EquipmentSheetSlot<'_>> = EquipmentSheetSlot::list(&tree.configs.ltx, &tree.list.items);
    let selection: ItemSelection = ItemSelection::of(matches);
    let selected: Vec<&Item> =
      selection.select(&tree.list.items, |item| ItemRenderArguments::has_model(matches, item))?;
    let renders: HashMap<&str, IconRenderConfig> = Self::read_renders(matches, &tree, &selected)?;

    ItemRenderArguments::warn_of_unused(matches, selected.iter().copied(), &output);
    xrf_output::info!(
      output,
      "Making a sheet of {} slots, {density} pixels a cell",
      slots.len()
    );

    let mut renderer: OffscreenRenderer = IconRendering::start(&tree.files)?;
    let composer: EquipmentSheetComposer = EquipmentSheetComposer {
      pictures: ItemIconPictures::new(tree.files.get_search().clone(), layout),
      density,
      job: CliJob::for_output(&output),
    };
    let sheet: EquipmentSheet = composer.compose(
      &slots,
      &|item| {
        let render: &IconRenderConfig = renders.get(item.section.as_str())?;

        render.visual.clone().or_else(|| item.visual.clone())
      },
      &mut |item| {
        let render: &IconRenderConfig = renders
          .get(item.section.as_str())
          .ok_or_else(|| XrfError::internal("an item not to be drawn was chosen"))?;
        let model: IconModel = IconModel::read_item(item, render, &tree.files)?;

        renderer
          .get_icons()
          .render(&model, &render.to_settings(density), item.icon.cells)
      },
    )?;
    let failed: usize = Self::print_notices(&sheet, &output);

    for section in &selection.sections {
      let is_shown: bool = sheet.pictures.iter().any(|picture| match &picture.content {
        SheetSlotContent::Shown { section: shown, .. } => shown == section,
        SheetSlotContent::Kept { .. } => false,
      });

      if !is_shown {
        xrf_output::warning!(
          output,
          "'{section}' was asked for, and the sheet shows no new picture of it"
        );
      }
    }

    if matches.get_flag("strict") && failed > 0 {
      return Err(XrfError::invalid(format!("{failed} pictures could not be had, so no sheet was written")).into());
    }

    StagedFile::write_creating_directories(destination, &Self::encode(&sheet.image, destination)?)?;

    Self::print_counts(&sheet, &output);

    if density != layout.cell_size {
      xrf_output::warning!(
        output,
        "The configs read {} pixels a cell: set icon_cell_size = {density} in [inventory] for the native game; X-Ray \
         engines read only {VANILLA_ICON_CELL_SIZE}",
        layout.cell_size
      );
    }

    let (width, height): (u32, u32) = sheet.image.dimensions();

    context.set_result(|| IconRenderSheetReport::new(destination, density, sheet))?;

    xrf_output::success!(
      output,
      "Saved the {width}x{height} sheet {} in {}",
      format_path(destination),
      xrf_units::format_duration(started_at.elapsed())
    );

    Ok(())
  }
}
