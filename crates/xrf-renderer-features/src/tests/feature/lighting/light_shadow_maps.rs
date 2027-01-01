use xrf_renderer_scene::fixtures::test_context::create_test_context;
use xrf_renderer_scene::fixtures::test_workers::create_workers;
use xrf_streaming::LoadWorkers;

use crate::feature::lighting::shadows::atlas::light_shadow_maps::LightShadowMaps;
use crate::feature::lighting::shadows::atlas::light_shadow_needs::LightShadowNeeds;

const SWAYING: LightShadowNeeds = LightShadowNeeds {
  is_swaying: true,
  is_casting: false,
};

// The static atlas is staged for a level with trees, and the translucent one waits for grass.
#[test]
fn holds_the_atlases_made_ahead_and_drops_those_nothing_needs() {
  let Some(context) = create_test_context("to make the lights' shadow atlases") else {
    return;
  };
  let device: &wgpu::Device = &context.device;
  let workers: LoadWorkers = create_workers();
  let mut maps: LightShadowMaps = LightShadowMaps::new(64);

  maps.stage(device, &workers, SWAYING);
  assert!(maps.atlas.is_made() && maps.statics.is_made());
  assert!(!maps.translucents.is_made());
  assert!(maps.atlas.get().is_none(), "none is read before it is held");

  maps.hold(device, LightShadowNeeds::default());
  assert!(maps.atlas.get().is_some());
  assert!(!maps.statics.is_made(), "dropped, as nothing sways");

  let held: wgpu::Texture = maps.atlas.get().expect("Held above").texture().clone();

  // Grass coming later makes its atlas in the frame, and staging again leaves what is held.
  maps.stage(device, &workers, SWAYING);
  maps.hold(
    device,
    LightShadowNeeds {
      is_swaying: true,
      is_casting: true,
    },
  );
  assert!(maps.statics.get().is_some() && maps.translucents.get().is_some());
  assert_eq!(maps.atlas.get().expect("Still held").texture(), &held);
}
