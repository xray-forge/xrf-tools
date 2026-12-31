use std::path::PathBuf;

use xrf_dds::DdsFile;
use xrf_editor_core::TauriResult;
use xrf_image::{ImageFileReader, PngFile, Rgba, RgbaImage};
use xrf_level_map_renderer::LevelMapDdsSettings;
use xrf_testing::GeneratedResources;
use xrf_texture::{TextureEncodingFormat, TextureEncodingQuality};

use crate::viewer::export::map::{
  MapExportAnnotations, MapExportFormat, MapExportOutcome, MapExportRequest, MapExporter,
};

fn write_map(name: &str) -> TauriResult<(PathBuf, PathBuf)> {
  let directory: PathBuf = GeneratedResources::path(&format!("map_export/{name}"));
  let map: RgbaImage = RgbaImage::from_fn(30, 20, |x, _| {
    if x < 15 {
      Rgba([255, 0, 0, 255])
    } else {
      Rgba([0, 0, 0, 0])
    }
  });

  let _ = xrf_fs::remove_dir_all(&directory);
  xrf_fs::create_dir_all(&directory).map_err(|error| error.to_string())?;

  let path: PathBuf = directory.join("map_zaton.png");

  PngFile::encode(&map)?.write_to_path(&path)?;
  xrf_fs::write(
    path.with_extension("svg"),
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 30 20"><rect x="15" y="0" width="15" height="20" fill="#ffffff"/></svg>"##,
  )
  .map_err(|error| error.to_string())?;

  Ok((directory, path))
}

fn new_request(path: PathBuf, target: PathBuf, format: MapExportFormat) -> MapExportRequest {
  MapExportRequest {
    path,
    target,
    format,
    long_side: 30,
    backdrop: None,
    annotations: None,
  }
}

#[test]
fn writes_a_dds_of_whole_blocks_still_covering_the_map() -> TauriResult<()> {
  let (directory, path) = write_map("dds")?;
  let target: PathBuf = directory.join("map_zaton.dds");
  let format: MapExportFormat = MapExportFormat::Dds(LevelMapDdsSettings {
    format: TextureEncodingFormat::Bc3,
    quality: TextureEncodingQuality::Fast,
    is_mipmapped: true,
  });

  // A width of 30 pixels is seven and a half blocks, resampled to eight rather than padded.
  assert_eq!(
    MapExporter::export(&new_request(path, target.clone(), format))?,
    MapExportOutcome { width: 32, height: 20 }
  );

  let metadata = DdsFile::read_from_path(&target)
    .map_err(|error| error.to_string())?
    .metadata();

  assert_eq!((metadata.width, metadata.height), (32, 20));
  assert!(metadata.mipmap_levels > 1);

  Ok(())
}

#[test]
fn lays_the_annotations_over_the_map_or_alone() -> TauriResult<()> {
  let (directory, path) = write_map("annotated")?;
  let over: PathBuf = directory.join("over.png");
  let alone: PathBuf = directory.join("alone.png");

  MapExporter::export(&MapExportRequest {
    annotations: Some(MapExportAnnotations::Over),
    ..new_request(path.clone(), over.clone(), MapExportFormat::Png)
  })?;
  MapExporter::export(&MapExportRequest {
    annotations: Some(MapExportAnnotations::Alone),
    backdrop: Some([0, 0, 255]),
    ..new_request(path, alone.clone(), MapExportFormat::Png)
  })?;

  let over: RgbaImage = ImageFileReader::read_rgba(&over)?;
  let alone: RgbaImage = ImageFileReader::read_rgba(&alone)?;

  assert_eq!(over.get_pixel(5, 10).0, [255, 0, 0, 255]);
  assert_eq!(over.get_pixel(25, 10).0, [255, 255, 255, 255]);
  // Without the map, its red is gone from under the backdrop.
  assert_eq!(alone.get_pixel(5, 10).0, [0, 0, 255, 255]);
  assert_eq!(alone.get_pixel(25, 10).0, [255, 255, 255, 255]);

  Ok(())
}

#[test]
fn writes_an_svg_only_of_the_annotations_alone() -> TauriResult<()> {
  let (directory, path) = write_map("svg")?;
  let target: PathBuf = directory.join("annotations.svg");

  assert!(MapExporter::export(&new_request(path.clone(), target.clone(), MapExportFormat::Svg)).is_err());
  assert!(!target.exists(), "a refused export writes nothing");
  assert_eq!(
    MapExporter::export(&MapExportRequest {
      annotations: Some(MapExportAnnotations::Alone),
      ..new_request(path.clone(), target.clone(), MapExportFormat::Svg)
    })?,
    MapExportOutcome { width: 30, height: 20 }
  );
  assert_eq!(
    xrf_fs::read_to_string(&target).map_err(|error| error.to_string())?,
    xrf_fs::read_to_string(path.with_extension("svg")).map_err(|error| error.to_string())?
  );

  Ok(())
}
