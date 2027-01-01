use std::path::{Path, PathBuf};

use xrf_editor_core::TauriResult;
use xrf_image::RgbaImage;
use xrf_level_map_renderer::LevelAnnotations;
use xrf_level_presentation::LevelObjectKind;
use xrf_level_source::LevelMapArea;
use xrf_testing::GeneratedResources;

use crate::viewer::export::map::{MapAnnotationsWriteOutcome, MapAnnotationsWriteRequest};

fn new_request(root: &Path) -> MapAnnotationsWriteRequest {
  MapAnnotationsWriteRequest {
    path: root.join("map.png"),
    area: LevelMapArea {
      min_x: -600.0,
      min_z: -615.0,
      max_x: 600.0,
      max_z: 585.0,
    },
    kinds: vec![LevelObjectKind::SmartTerrains],
    is_labelled: false,
  }
}

// The annotations have the map's captured size, regardless of the request's area.
#[test]
fn writes_the_annotations_over_a_map_at_the_size_it_was_captured() -> TauriResult<()> {
  let root: PathBuf = GeneratedResources::path("level_annotations/write");
  let target: PathBuf = root.join("map.svg");
  let request: MapAnnotationsWriteRequest = new_request(&root);

  let _ = xrf_fs::remove_dir_all(&root);

  xrf_fs::create_dir_all(&root).expect("directory created");
  RgbaImage::new(40, 20).save(&request.path).expect("map written");

  let MapAnnotationsWriteOutcome { svg, unreadable } = request.write(&LevelAnnotations::default(), &target)?;

  assert!(svg.contains(r#"viewBox="0 0 40 20""#));
  assert!(svg.contains(r#"<g id="smart-terrains""#));
  assert!(unreadable.is_empty());
  assert_eq!(xrf_fs::read_to_string(&target).expect("annotations written"), svg);

  Ok(())
}

#[test]
fn refuses_a_map_it_cannot_read() {
  let root: PathBuf = GeneratedResources::path("level_annotations/no_map");

  assert!(
    new_request(&root)
      .write(&LevelAnnotations::default(), &root.join("map.svg"))
      .is_err()
  );
}
