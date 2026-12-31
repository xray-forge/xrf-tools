use xrf_material::{XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDraw};
use xrf_renderer_contract::{StaticSector, VertexLayout};
use xrf_renderer_core::UploadContext;

use crate::scene::static_scene::item::sector::static_sector_records::StaticSectorRecords;
use crate::scene::static_scene::item::sector::static_staged_sector::StaticStagedSector;
use crate::scene::static_scene::trace::static_trace_density::StaticTraceDensity;
use crate::tests::scene::static_scene::sector_fixture::create_sector;
use crate::tests::support::test_context::{create_own_test_context, create_test_context};

// Triangle density words are measured at staging for cut-out sections alone, as the scene measures them; both of the
// fixture's sections use shader 0.
#[test]
fn measures_the_density_words_of_cut_out_sections_alone_as_it_stages() {
  let Some(context) = create_test_context("to stage a sector") else {
    return;
  };
  let cut_out: XraySurfaceDescriptor = XraySurfaceDescriptor {
    shader: Some(String::from("default")),
    draw: XraySurfaceDraw::AlphaTested { reference: 200 },
    ..XraySurfaceDescriptor::opaque(
      None,
      XraySurfaceDeclaration::Described {
        class: String::from("LM_AREF"),
        is_alpha_used: None,
        alpha_reference: None,
        is_strict_sorting: false,
      },
    )
  };
  let sector: StaticSector = StaticSector::from(create_sector(0));
  let expected: Vec<u32> = StaticTraceDensity::measure(VertexLayout::Baked, &sector.baked.words, &[0, 1, 2, 0, 2, 3]);
  let staged: StaticStagedSector =
    StaticStagedSector::stage(&UploadContext::new(&context.device), sector, &[cut_out]).expect("the sector stages");
  let opaque: StaticStagedSector = StaticStagedSector::stage(
    &UploadContext::new(&context.device),
    StaticSector::from(create_sector(0)),
    &[],
  )
  .expect("the sector stages");

  let [first, second] = staged.records.writer.trace_geometries.as_slice() else {
    panic!("both sections are traced");
  };

  assert!(first.is_cut_out && second.is_cut_out);
  assert_eq!([first.first_density, second.first_density], [0, expected.len() as u32]);
  assert_eq!(staged.records.writer.trace_densities[..expected.len()], expected);
  assert_eq!(staged.records.writer.trace_densities.len(), expected.len() + 1);
  assert!(opaque.records.writer.trace_densities.is_empty());
}

// Records built off the render thread name their surfaces by number, which adding the sector turns into rows; both of
// the fixture's sections share one.
#[test]
fn numbers_a_sectors_surfaces_until_the_scene_gives_them_rows() {
  let Some(context) = create_test_context("to stage a sector") else {
    return;
  };
  let mut records: StaticSectorRecords = StaticStagedSector::stage(
    &UploadContext::new(&context.device),
    StaticSector::from(create_sector(0)),
    &[],
  )
  .expect("the sector stages")
  .records;
  let list = |records: &StaticSectorRecords| -> Vec<u32> {
    let traced = records.writer.trace_geometries.iter().map(|it| it.surface);

    records.writer.slots.iter().map(|it| it.surface).chain(traced).collect()
  };

  assert_eq!(records.surfaces.len(), 1);
  assert_eq!(list(&records), [1; 4]);

  records.writer.relocate_surfaces(&[0, 9]);

  assert_eq!(list(&records), [9; 4]);
}

#[test]
fn refuses_to_stage_a_sector_on_a_lost_gpu() {
  let Some(context) = create_own_test_context("to lose") else {
    return;
  };

  context.device.destroy();

  assert!(
    StaticStagedSector::stage(
      &UploadContext::new(&context.device),
      StaticSector::from(create_sector(0)),
      &[]
    )
    .is_err()
  );
}
