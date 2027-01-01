use std::path::PathBuf;
use std::time::Instant;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, WrittenFiles, format_path};
use xrf_icon_renderer::{IconQuality, ItemRenders, ItemTree};
use xrf_item::{Item, ItemIconSheet, VANILLA_ICON_CELL_SIZE};
use xrf_output::OutputOptions;
use xrf_sprite::{
  EquipmentSheet, EquipmentSheetComposer, EquipmentSheetEntry, EquipmentSheetSlot, EquipmentSlotEdits,
  ItemIconPictures, SheetSlotContent, ShownPictureSource, SlotKeptReason,
};

use crate::arguments::{IconPictureArguments, ItemRenderArguments, ItemSelection, ItemTreeArguments};
use crate::icon_rendering::IconRendering;
use crate::render_sheet::report::IconRenderSheetReport;

#[derive(Default)]
pub(crate) struct RenderSheetCommand;

impl RenderSheetCommand {
  /// Reads the settings of each of `items` that a model draws.
  ///
  /// All are read before anything is drawn, so an invalid section stops the run at once.
  fn read_renders<'a>(
    matches: &ArgMatches,
    tree: &'a ItemTree,
    items: &[&Item],
    quality: IconQuality,
  ) -> XrfResult<ItemRenders<'a>> {
    let mut renders: ItemRenders<'a> = ItemRenders::new(tree, quality);

    for item in items {
      if let Some(render) = ItemRenderArguments::read(matches, tree, item)? {
        renders.insert(item, render);
      }
    }

    Ok(renders)
  }

  /// Warns about slots of `sheet` that differ from their items' configs, and returns the number of failed pictures.
  fn print_notices(sheet: &EquipmentSheet, output: &OutputOptions) -> usize {
    let mut failed: usize = 0;

    for EquipmentSheetEntry { picture, .. } in &sheet.entries {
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

  /// Prints the number of slots of `sheet` by the source of their picture.
  fn print_counts(sheet: &EquipmentSheet, output: &OutputOptions) {
    let print = |origin: &str, is_counted: &dyn Fn(&SheetSlotContent) -> bool| {
      let count: usize = sheet
        .entries
        .iter()
        .filter(|it| is_counted(&it.picture.content))
        .count();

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
    CommandInput::paths("Gamedata directory or installation whose sheet is made. Repeat to layer roots")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Make a tree's inventory sheet, with each item drawn from its model in the cells its configs assign")
      .arg(
        Arg::new("dest")
          .help(
            "Path of the sheet to write, a .dds or a .png. Engines read it from a tree's \
              textures/ui/ui_icon_equipment.dds",
          )
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("strict")
          .help("Write nothing if an item's picture is unavailable, instead of keeping what its slot showed")
          .long("strict")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("force")
          .help("Overwrite an existing sheet")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      );

    ItemTreeArguments::declare(ItemRenderArguments::declare(ItemSelection::declare(command), None))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let started_at: Instant = Instant::now();
    let output: OutputOptions = context.get_output().clone();
    let destination: &PathBuf = matches.get_one::<PathBuf>("dest").expect("Expected a destination");

    EquipmentSheet::require_format(destination)?;

    let written: WrittenFiles = WrittenFiles::of_path(destination);

    written.ensure_free(matches.get_flag("force"))?;
    // Found here, since the sheet is written only after every item is drawn.
    written.ensure_writable()?;

    let tree: ItemTree = ItemTreeArguments::open(matches)?;
    let layout: ItemIconSheet = ItemIconSheet {
      cell_size: tree.list.cell_size,
    };
    let quality: IconQuality = IconPictureArguments::get_quality(matches, layout.cell_size);
    let density: u32 = quality.density;
    let slots: Vec<EquipmentSheetSlot<'_>> =
      EquipmentSheetSlot::list(&tree.configs.ltx, &tree.list.items, &EquipmentSlotEdits::default());
    let selection: ItemSelection = ItemSelection::of(matches);
    let selected: Vec<&Item> =
      selection.select(&tree.list.items, |item| ItemRenderArguments::has_model(matches, item))?;
    let renders: ItemRenders<'_> = Self::read_renders(matches, &tree, &selected, quality)?;

    ItemRenderArguments::warn_of_unused(matches, selected.iter().copied(), &output);
    xrf_output::info!(
      output,
      "Making a sheet of {} slots, {density} pixels a cell",
      slots.len()
    );

    let mut rendering: IconRendering = IconRendering::start(&tree.files)?;
    let composer: EquipmentSheetComposer = EquipmentSheetComposer {
      pictures: ItemIconPictures::new(tree.files.get_search().clone(), layout),
      density,
      job: CliJob::for_output(&output),
    };
    let sheet: EquipmentSheet = composer.compose(&slots, &|item| renders.find_model(item), &mut |item| {
      renders.draw(item, rendering.get_icons())
    })?;
    let failed: usize = Self::print_notices(&sheet, &output);

    for section in &selection.sections {
      let is_shown: bool = sheet.entries.iter().any(|entry| match &entry.picture.content {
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
      context.set_result(|| IconRenderSheetReport::new(destination, density, sheet, false))?;

      return Err(XrfError::invalid(format!("{failed} pictures could not be had, so no sheet was written")).into());
    }

    StagedFile::write_creating_directories(destination, &sheet.encode(destination)?)?;

    Self::print_counts(&sheet, &output);

    if density != layout.cell_size {
      xrf_output::warning!(
        output,
        "The configs read {} pixels a cell: set icon_cell_size = {density} in [inventory] for the native game; X-Ray \
         engines read only {VANILLA_ICON_CELL_SIZE}",
        layout.cell_size
      );
    }

    let (width, height): (u32, u32) = sheet.ground.dimensions();

    context.set_result(|| IconRenderSheetReport::new(destination, density, sheet, true))?;

    xrf_output::success!(
      output,
      "Saved the {width}x{height} sheet {} in {}",
      format_path(destination),
      xrf_units::format_duration(started_at.elapsed())
    );

    Ok(())
  }
}
