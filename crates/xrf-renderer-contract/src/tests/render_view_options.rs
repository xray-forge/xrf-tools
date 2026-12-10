use crate::feature::image::display::render_tonemap_mode::RenderTonemapMode;
use crate::feature::lighting::model::render_color_space::RenderColorSpace;
use crate::feature::lighting::model::render_light_level::RenderLightLevel;
use crate::view::render_view_options::RenderViewOptions;

fn linear() -> RenderViewOptions {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.features.color_space = RenderColorSpace::Linear;

  options
}

#[test]
fn the_gamma_color_space_is_the_default() {
  assert_eq!(
    RenderViewOptions::default().features.color_space,
    RenderColorSpace::Gamma
  );
  assert!(!RenderViewOptions::default().is_light_linear());
  assert!(!RenderViewOptions::default().is_scene_linear());
}

// Linear lighting holds the scene as linear light whatever the tonemap asks, and neither is physical nor linear
// unlit or in wireframe, where nothing is lit.
#[test]
fn physical_light_holds_a_linear_scene_while_lit_and_solid() {
  let lit: RenderViewOptions = linear();

  assert_eq!(lit.features.tonemap, RenderTonemapMode::Combine);
  assert!(lit.is_light_linear());
  assert!(lit.is_scene_linear());
  assert_eq!(lit.get_physical_light_level(), Some(RenderLightLevel::Authored));

  let mut unlit: RenderViewOptions = linear();

  unlit.mode.is_lit = false;
  assert!(!unlit.is_light_linear());
  assert!(!unlit.is_scene_linear());
  assert_eq!(unlit.get_physical_light_level(), None);

  let mut wireframe: RenderViewOptions = linear();

  wireframe.mode.is_wireframe = true;
  assert!(!wireframe.is_light_linear());
}
