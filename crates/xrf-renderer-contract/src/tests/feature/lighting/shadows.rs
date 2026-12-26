use crate::feature::lighting::render_shadow_settings::{RENDER_MAX_SHADOW_FILTER, RenderShadowSettings};

// A width of zero would give a NaN cascade that redraws every frame.
#[test]
fn reads_the_cascades_and_the_filter_within_their_bounds() {
  let settings: RenderShadowSettings = RenderShadowSettings {
    cascades: vec![0.0, f32::NAN, f32::INFINITY, 20.0],
    filter: 9,
    ..RenderShadowSettings::default()
  };

  assert_eq!(
    (0..5)
      .map(|index| settings.get_cascade_width(index))
      .collect::<Vec<f32>>(),
    [1.0, 1.0, 10_000.0, 20.0, 1.0]
  );
  assert_eq!(settings.get_filter(), RENDER_MAX_SHADOW_FILTER);
  assert_eq!(settings.get_reach(2), Some(1.0));
}
