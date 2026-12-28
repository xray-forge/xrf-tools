use xrf_renderer_core::{FrameEncoder, UploadContext};

use crate::scene::static_scene::geometry::static_geometry::StaticGeometry;
use crate::scene::static_scene::geometry::static_impostor::StaticImpostor;
use crate::scene::static_scene::geometry::static_impostor_corner::StaticImpostorCorner;
use crate::scene::static_scene::geometry::static_spans::StaticSpans;
use crate::scene::static_scene::item::sector::static_staged_records::StaticStagedRecords;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;
use crate::tests::support::test_context::create_test_context;

// An impostor's corners and a vertex's bone links are several values each, but one element of their ranges.
#[test]
fn stages_as_many_elements_as_the_ranges_hold() {
  let Some(context) = create_test_context("to stage records") else {
    return;
  };
  let mut writer: StaticSceneWriter<'_> = StaticSceneWriter::default();

  writer.impostors = vec![StaticImpostor::default(); 2];
  writer.corners = vec![[StaticImpostorCorner::default(); StaticImpostor::CORNERS]; 2];
  writer.skins = vec![[0; 2]; 3];

  let mut geometry: StaticGeometry = StaticGeometry::new(&context.device);
  let mut encoder: FrameEncoder = FrameEncoder::new(&context.device, FrameEncoder::create_belt(&context.device));
  let spans: StaticSpans = geometry
    .allocate(&context.device, &mut encoder, &writer)
    .expect("the ranges are allocated");
  let staged: StaticStagedRecords =
    StaticStagedRecords::stage(&UploadContext::new(&context.device), &writer).expect("the records stage");

  for run in &staged.runs {
    assert_eq!(
      Some(run.records.count),
      run.kind.find_span(&spans).map(|span| span.get_count()),
      "{:?}",
      run.kind
    );
  }

  assert_eq!(staged.runs.len(), 3);
  geometry.copy(&spans, &writer, &staged);
}
