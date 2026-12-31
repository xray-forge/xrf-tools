use std::path::{Path, PathBuf};

use xrf_editor_core::TauriResult;
use xrf_fs::StagedFile;
use xrf_image::{ImageFileReader, PngFile, RgbaImage, imageops};
use xrf_level_map_renderer::LevelMapPicture;

use crate::viewer::LevelViewerDirectory;
use crate::viewer::export::map::annotations::AnnotationCanvas;
use crate::viewer::export::map::{MapExportAnnotations, MapExportOutcome, MapExportRequest};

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
    let Some(format) = format.to_picture_format() else {
      let (Some(MapExportAnnotations::Alone), Some(svg)) = (annotations, &svg) else {
        return Err("Only a level map's annotations alone are exported as an SVG".to_string());
      };

      let (width, height): (u32, u32) = ImageFileReader::read_size(source)
        .map_err(|error| format!("Failed to read map '{}': {error}", source.display()))?;

      StagedFile::write(target, svg.as_bytes())
        .map_err(|error| format!("Failed to write annotations '{}': {error}", target.display()))?;

      return Ok(MapExportOutcome { width, height });
    };

    let mut image: RgbaImage = LevelMapPicture::resize(Self::read_capture(source)?, format, *long_side);
    let (width, height): (u32, u32) = image.dimensions();

    if let (Some(annotations), Some(svg)) = (annotations, &svg) {
      let drawn: RgbaImage = AnnotationCanvas::rasterise(svg, (width, height))?;

      match annotations {
        MapExportAnnotations::Over => imageops::overlay(&mut image, &drawn, 0, 0),
        MapExportAnnotations::Alone => image = drawn,
      }
    }

    if let Some(backdrop) = backdrop {
      LevelMapPicture::flatten_onto(&mut image, *backdrop);
    }

    // Encoded in full first, so a failed write leaves no partial file.
    let encoded: Vec<u8> = LevelMapPicture::encode(image, format)
      .map_err(|error| format!("Failed to encode map '{}': {error}", target.display()))?;

    StagedFile::write(target, &encoded)
      .map_err(|error| format!("Failed to write map '{}': {error}", target.display()))?;

    Ok(MapExportOutcome { width, height })
  }

  /// Reads a capture's PNG without a size limit: a map of 16384 pixels a side takes a gigabyte decoded, twice the
  /// decoder's default limit.
  fn read_capture(source: &Path) -> TauriResult<RgbaImage> {
    let bytes: Vec<u8> =
      xrf_fs::read(source).map_err(|error| format!("Failed to read '{}': {error}", source.display()))?;

    PngFile::decode_unlimited(&bytes).map_err(|error| format!("Failed to decode '{}': {error}", source.display()))
  }
}
