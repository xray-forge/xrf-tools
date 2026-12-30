use std::sync::Arc;

use xrf_dds::ImageFormat;
use xrf_fs::format_path;
use xrf_job::JobOutcome;
use xrf_output::{OutputKind, OutputOptions};
use xrf_texture::ImageFileReshape;

use crate::description::{DescriptionSpriteOptions, DescriptionSpriteResult};
use crate::equipment::EquipmentSpritePackResult;
use crate::report::{SpriteListener, SpriteNotice};

/// Prints the notices and counts of sprite runs, which print nothing themselves.
pub struct SpriteRunPrinter;

impl SpriteRunPrinter {
  /// Creates a listener that prints every notice to `output`, or returns `None` when warnings are hidden.
  pub fn new_listener(output: &OutputOptions) -> Option<SpriteListener> {
    if !output.is_visible(OutputKind::Warning) {
      return None;
    }

    let output: OutputOptions = output.clone();

    Some(Arc::new(move |notice: &SpriteNotice| {
      Self::print_event(notice, &output);
    }))
  }

  /// Prints a notice as a warning.
  pub fn print_event(notice: &SpriteNotice, output: &OutputOptions) {
    xrf_output::warning!(output, "{}", Self::format_notice(notice));
  }

  /// Formats a notice as one line of text.
  pub fn format_notice(notice: &SpriteNotice) -> String {
    match notice {
      SpriteNotice::IconUnreadable { path, section, reason } => {
        format!("Skip icon {} / '{section}', reason: {reason}", format_path(path))
      }
      SpriteNotice::SlotConflict {
        x,
        y,
        previous,
        section,
      } => format!(
        "Slot {x}:{y} is claimed by '{previous}' and '{section}' with different icons, only the last one packed \
         survives"
      ),
      SpriteNotice::UnmarkedSlotsEmpty { count } => format!(
        "Left {count} slot(s) of the new sheet empty, as their items are not marked with $inventory_icon = true. To keep \
         their pictures, pack over a copy of the sheet that has them"
      ),
      SpriteNotice::IconOutsideSheet { section } => {
        format!("Skip icon of '{section}', it reaches outside the sheet")
      }
      SpriteNotice::SpriteUnreadable { path, sheet, reason } => {
        format!(
          "Skip sprite {} of {sheet}, not able to read: {reason}",
          format_path(path)
        )
      }
      SpriteNotice::SpriteOutsideSheet {
        id,
        max_x,
        max_y,
        width,
        height,
        sheet,
      } => format!(
        "Skip sprite '{id}', it ends at {max_x}:{max_y}, outside its sheet of {width}x{height} ({})",
        format_path(sheet)
      ),
      SpriteNotice::SheetUnreadable { path, reason } => {
        format!("Skip file {}, not able to read: {reason}", format_path(path))
      }
      SpriteNotice::SheetWithoutSprites { name } => {
        format!("Skip sheet {name}, none of its sprites could be read")
      }
      SpriteNotice::SheetReshaped {
        path,
        width,
        height,
        mipmap_levels,
        replaced,
      } => match replaced {
        ImageFileReshape::Unreadable { reason } => {
          format!(
            "Cannot compare shape against replaced file {}: {reason}",
            format_path(path)
          )
        }
        ImageFileReshape::Reshaped {
          width: replaced_width,
          height: replaced_height,
          mipmap_levels: replaced_mipmap_levels,
        } => format!(
          "Replacing {} of {replaced_width}x{replaced_height} with {replaced_mipmap_levels} mipmap levels by \
           {width}x{height} with {mipmap_levels} mipmap levels",
          format_path(path)
        ),
      },
      SpriteNotice::DescriptionUnparsable { path, reason } => {
        format!("Error parsing XML file: {} - {reason}", format_path(path))
      }
      SpriteNotice::DescriptionWithoutWindow { path } => {
        format!("Got no 'w' tag for file '{}'", format_path(path))
      }
      SpriteNotice::FileWithoutName => String::from("Invalid file node supplied without name attribute"),
      SpriteNotice::FileWithoutTextures { name, path } => {
        format!(
          "Skip definitions node \"{name}\" without textures (in {})",
          format_path(path)
        )
      }
      SpriteNotice::TextureNodeIncomplete { id, attributes } => format!(
        "Skip texture node: {} ({})",
        id.as_deref().unwrap_or("unknown"),
        attributes
          .iter()
          .map(|(name, value)| format!("{name}={value}"))
          .collect::<Vec<String>>()
          .join(",")
      ),
    }
  }

  /// Prints how many icons a completed equipment pack drew, and whether onto a new sheet of `format` or over the one that
  /// was there, and nothing for a cancelled one.
  pub fn print_equipment_pack(result: &EquipmentSpritePackResult, format: ImageFormat, output: &OutputOptions) {
    if result.outcome != JobOutcome::Completed {
      return;
    }

    if result.is_update {
      xrf_output::info!(
        output,
        "Packed {} icons over the sheet there was, which keeps its other pictures",
        result.packed_count
      );
    } else {
      xrf_output::info!(output, "Packed {} icons in {format} format", result.packed_count);
    }
  }

  /// Prints how many icons an equipment unpack wrote.
  pub fn print_equipment_unpack(unpacked: u32, output: &OutputOptions) {
    xrf_output::info!(output, "Unpacked {unpacked} icons");
  }

  /// Prints which description a pack read and how many of its files it packed.
  pub fn print_description_pack(
    options: &DescriptionSpriteOptions,
    result: &DescriptionSpriteResult,
    output: &OutputOptions,
  ) {
    Self::print_description_source(options, output);

    xrf_output::info!(output, "Packing for {} files", result.files + result.skipped_files);
    xrf_output::info!(output, "Packed {} files", result.files);
  }

  /// Prints which description an unpack read and how many of its files it unpacked.
  pub fn print_description_unpack(
    options: &DescriptionSpriteOptions,
    result: &DescriptionSpriteResult,
    output: &OutputOptions,
  ) {
    Self::print_description_source(options, output);

    xrf_output::info!(output, "Unpacking for {} files", result.files + result.skipped_files);
    xrf_output::info!(output, "Unpacked {} files", result.files);
  }

  /// Prints the directory a run read its descriptions from, and nothing for a single file, which the caller names.
  fn print_description_source(options: &DescriptionSpriteOptions, output: &OutputOptions) {
    if options.description.is_dir() {
      xrf_output::info!(
        output,
        "Check texture descriptions from directory: {}",
        format_path(&options.description)
      );
    }
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use super::SpriteRunPrinter;
  use crate::report::SpriteNotice;

  #[test]
  fn prints_a_slot_conflict_on_one_line() {
    assert_eq!(
      SpriteRunPrinter::format_notice(&SpriteNotice::SlotConflict {
        x: 5,
        y: 2,
        previous: String::from("wpn_ak74"),
        section: String::from("wpn_ak74_nimble"),
      }),
      "Slot 5:2 is claimed by 'wpn_ak74' and 'wpn_ak74_nimble' with different icons, only the last one packed survives"
    );
  }

  #[test]
  fn names_the_file_of_a_sprite_that_could_not_be_read() {
    assert_eq!(
      SpriteRunPrinter::format_notice(&SpriteNotice::SpriteUnreadable {
        path: PathBuf::from("red.dds"),
        sheet: String::from("ui\\sheet"),
        reason: String::from("no such file"),
      }),
      "Skip sprite red.dds of ui\\sheet, not able to read: no such file"
    );
  }
}
