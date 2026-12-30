use std::path::PathBuf;

use xrf_dds::{DdsFile, DdsMipChain};
use xrf_editor_core::TauriResult;
use xrf_fs::StagedFile;
use xrf_image::imageops::FilterType;
use xrf_image::{ImageFileReader, RgbaImage, imageops};

use crate::viewer::export::map::annotations::AnnotationCanvas;
use crate::viewer::export::map::{MapExportAnnotations, MapExportFormat, MapExportOutcome, MapExportRequest};
use crate::viewer::{LevelViewerDirectory, ViewerImage};

/// Exports a level map capture, resized and optionally flattened, as a PNG, an uncompressed TGA or a DDS, or its
/// annotations alone as an SVG.
pub(crate) struct MapExporter;

impl MapExporter {
  /// Writes the export described by `request` and returns its size.
  ///
  /// # Errors
  ///
  /// Returns an error when the capture cannot be read, or the export cannot be encoded or written.
  pub(crate) fn export(request: &MapExportRequest) -> TauriResult<MapExportOutcome> {
    let MapExportRequest {
      path: source,
      target,
      format,
      long_side,
      backdrop,
      annotations,
    } = request;
    let svg: Option<String> = annotations
      .map(|_| {
        let path: PathBuf = LevelViewerDirectory::get_annotations_path(source);

        xrf_fs::read_to_string(&path)
          .map_err(|error| format!("Failed to read annotations '{}': {error}", path.display()))
      })
      .transpose()?;

    // The annotations are copied as drawn, since a vector needs no resize.
    if let MapExportFormat::Svg = format {
      let (Some(MapExportAnnotations::Alone), Some(svg)) = (annotations, &svg) else {
        return Err(Self::refuse_svg());
      };

      let (width, height): (u32, u32) = ImageFileReader::read_size(source)
        .map_err(|error| format!("Failed to read map '{}': {error}", source.display()))?;

      StagedFile::write(target, svg.as_bytes())
        .map_err(|error| format!("Failed to write annotations '{}': {error}", target.display()))?;

      return Ok(MapExportOutcome { width, height });
    }

    let capture: RgbaImage = ViewerImage::read_capture(source)?;
    let (width, height): (u32, u32) = match format {
      MapExportFormat::Dds(_) => ViewerImage::get_dds_export_size(capture.dimensions(), *long_side),
      _ => ViewerImage::get_export_size(capture.dimensions(), *long_side),
    };
    let mut image: RgbaImage = if (width, height) == capture.dimensions() {
      capture
    } else {
      // Lanczos, as `CDemoRecord` resamples its level map.
      imageops::resize(&capture, width, height, FilterType::Lanczos3)
    };

    if let (Some(annotations), Some(svg)) = (annotations, &svg) {
      let drawn: RgbaImage = AnnotationCanvas::rasterise(svg, (width, height))?;

      match annotations {
        MapExportAnnotations::Over => imageops::overlay(&mut image, &drawn, 0, 0),
        MapExportAnnotations::Alone => image = drawn,
      }
    }

    if let Some(backdrop) = backdrop {
      ViewerImage::flatten_onto(&mut image, *backdrop);
    }

    let encoded: Vec<u8> = match format {
      MapExportFormat::Png => ViewerImage::encode_png(&image, target)?,
      MapExportFormat::Tga => ViewerImage::encode_tga(&image, target)?,
      MapExportFormat::Svg => return Err(Self::refuse_svg()),
      MapExportFormat::Dds(export) => {
        let dds: DdsFile = DdsMipChain::build(image, export.to_mipmaps())
          .and_then(|chain| export.to_encoding().encode(&chain))
          .map_err(|error| format!("Failed to encode map '{}': {error}", target.display()))?;

        dds
          .write_to_bytes()
          .map_err(|error| format!("Failed to encode map '{}': {error}", target.display()))?
      }
    };

    // Encoded in full first, so a failed write leaves no partial file.
    StagedFile::write(target, &encoded)
      .map_err(|error| format!("Failed to write map '{}': {error}", target.display()))?;

    Ok(MapExportOutcome { width, height })
  }

  fn refuse_svg() -> String {
    "Only a level map's annotations alone are exported as an SVG".to_string()
  }
}
