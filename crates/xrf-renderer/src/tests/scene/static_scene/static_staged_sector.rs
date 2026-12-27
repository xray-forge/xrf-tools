use xrf_material::{XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDraw};
use xrf_renderer_contract::{StaticLayout, StaticSector};
use xrf_renderer_core::UploadContext;

use crate::scene::static_scene::item::static_staged_sector::StaticStagedSector;
use crate::scene::static_scene::trace::static_trace_density::StaticTraceDensity;
use crate::tests::scene::static_scene::sector_fixture::create_sector;
use crate::tests::support::test_context::create_test_context;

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
  let expected: Vec<u32> = StaticTraceDensity::measure(StaticLayout::Baked, &sector.baked.words, &[0, 1, 2, 0, 2, 3]);
  let staged: StaticStagedSector =
    StaticStagedSector::stage(&UploadContext::new(&context.device), sector, &[cut_out]).expect("the sector stages");
  let opaque: StaticStagedSector = StaticStagedSector::stage(
    &UploadContext::new(&context.device),
    StaticSector::from(create_sector(0)),
    &[],
  )
  .expect("the sector stages");

  assert_eq!(staged.get_section_densities(0), expected.as_slice());
  assert_eq!(staged.get_section_densities(1).len(), 1);
  assert!(opaque.get_section_densities(0).is_empty() && opaque.get_section_densities(1).is_empty());
}

#[test]
fn refuses_to_stage_a_sector_on_a_lost_gpu() {
  let Some(context) = create_test_context("to lose") else {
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
