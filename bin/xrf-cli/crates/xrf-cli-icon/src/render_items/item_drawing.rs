use std::path::Path;

use xrf_cli_core::terminal::CliJob;
use xrf_error::{XrfError, XrfResult};
use xrf_icon_renderer::{IconQuality, ModelFiles};
use xrf_image::RgbaImage;
use xrf_job::JobScope;
use xrf_job::parallel::join;
use xrf_output::OutputOptions;

use crate::icon_rendering::IconRendering;
use crate::render_items::drawn_icon::DrawnIcon;
use crate::render_items::encoded_icon::EncodedIcon;
use crate::render_items::planned_icon::PlannedIcon;
use crate::render_items::skipped_item::SkippedItem;

/// Icons of items drawn one after another through one renderer, and held until all are, so that a refused run leaves
/// nothing on disk.
#[derive(Default)]
pub(crate) struct ItemDrawing {
  /// Sections of the items drawn.
  pub(crate) rendered: Vec<String>,
  pub(crate) skipped: Vec<SkippedItem>,
  pub(crate) icons: Vec<EncodedIcon>,
}

impl ItemDrawing {
  /// Draws the icons of `planned` from the models in `files`, for files in `destination`.
  ///
  /// # Errors
  ///
  /// Returns an error when the renderer fails, which would fail every other item too, or an icon cannot be encoded.
  pub(crate) fn draw(
    planned: &[PlannedIcon<'_>],
    files: &ModelFiles,
    quality: IconQuality,
    destination: &Path,
    output: &OutputOptions,
  ) -> XrfResult<Self> {
    let mut rendering: IconRendering = IconRendering::start(files)?;
    let working: JobScope = CliJob::for_output(output).enter("Drawing icons", Some(planned.len() as u64));
    let mut drawing: Self = Self::default();
    // The last icon is encoded while the next one is drawn, so the renderer never waits for an encode.
    let mut last: Option<DrawnIcon> = None;

    for PlannedIcon { item, render, name } in planned {
      let before: Option<DrawnIcon> = last.take();
      let (drawn, encoded): (XrfResult<RgbaImage>, XrfResult<Option<EncodedIcon>>) = join(
        || rendering.get_icons().render_item(item, render, quality, files),
        || before.map(EncodedIcon::new).transpose(),
      );

      drawing.icons.extend(encoded?);
      working.advance();

      match drawn {
        Ok(image) => {
          last = Some(DrawnIcon {
            path: destination.join(name),
            image,
          });
          drawing.rendered.push(item.section.clone());
        }
        Err(error @ XrfError::Internal { .. }) => return Err(error),
        Err(error) => drawing.skipped.push(SkippedItem {
          section: item.section.clone(),
          reason: error.to_string(),
        }),
      }
    }

    drawing.icons.extend(last.map(EncodedIcon::new).transpose()?);

    Ok(drawing)
  }
}
