use crate::contract::ui_overlay::render_ui_overlay::RenderUiOverlay;
use crate::contract::ui_overlay::render_ui_overlay_mesh::RenderUiOverlayMesh;
use crate::contract::ui_overlay::render_ui_overlay_texture::RenderUiOverlayTexture;
use crate::contract::ui_overlay::render_ui_overlay_texture_id::RenderUiOverlayTextureId;
use crate::contract::ui_overlay::render_ui_overlay_textures::RenderUiOverlayTextures;
use crate::viewport::ui_overlay::ui_overlay_region::UiOverlayRegion;
use crate::viewport::ui_overlay::viewport_ui_overlay::ViewportUiOverlay;

const ATLAS: RenderUiOverlayTextureId = RenderUiOverlayTextureId(0);

fn create_set(origin: Option<[u32; 2]>, width: u32, height: u32, value: u8) -> RenderUiOverlayTexture {
  RenderUiOverlayTexture {
    id: ATLAS,
    origin,
    width,
    height,
    pixels: vec![value; width as usize * height as usize * 4],
    is_nearest: false,
  }
}

fn change(ui_overlay: &mut ViewportUiOverlay, set: Vec<RenderUiOverlayTexture>, free: Vec<RenderUiOverlayTextureId>) {
  ui_overlay.change_textures(RenderUiOverlayTextures { set, free });
}

#[test]
fn region_patches_the_image_and_widens_what_changed() {
  let mut ui_overlay: ViewportUiOverlay = ViewportUiOverlay::default();

  change(&mut ui_overlay, vec![create_set(None, 4, 4, 0)], vec![]);
  ui_overlay.changed.clear();
  change(
    &mut ui_overlay,
    vec![create_set(Some([1, 2]), 2, 1, 9), create_set(Some([3, 0]), 1, 1, 7)],
    vec![],
  );

  let pixels: &[u8] = &ui_overlay.images[&ATLAS].pixels;

  // Row 2, columns 1 and 2 hold the first region; row 0, column 3 the second.
  assert_eq!(&pixels[(2 * 4 + 1) * 4..(2 * 4 + 3) * 4], &[9; 8]);
  assert_eq!(&pixels[3 * 4..4 * 4], &[7; 4]);
  assert_eq!(pixels.iter().filter(|value| **value != 0).count(), 12);
  assert_eq!(ui_overlay.changed[&ATLAS], UiOverlayRegion::new(1, 0, 3, 3));
}

#[test]
fn whole_image_replaces_what_changed_of_a_larger_one_before_it() {
  let mut ui_overlay: ViewportUiOverlay = ViewportUiOverlay::default();

  change(
    &mut ui_overlay,
    vec![create_set(None, 8, 8, 0), create_set(None, 2, 4, 1)],
    vec![],
  );

  assert_eq!(ui_overlay.images[&ATLAS].pixels.len(), 2 * 4 * 4);
  assert_eq!(ui_overlay.changed[&ATLAS], UiOverlayRegion::new(0, 0, 2, 4));
}

#[test]
fn changes_that_do_not_fit_are_left_out() {
  let mut ui_overlay: ViewportUiOverlay = ViewportUiOverlay::default();

  change(&mut ui_overlay, vec![create_set(Some([0, 0]), 1, 1, 1)], vec![]);
  assert!(ui_overlay.images.is_empty());

  change(&mut ui_overlay, vec![create_set(None, 2, 2, 0)], vec![]);
  ui_overlay.changed.clear();
  change(
    &mut ui_overlay,
    vec![
      create_set(Some([1, 1]), 2, 1, 5),
      RenderUiOverlayTexture {
        pixels: vec![1; 3],
        ..create_set(Some([0, 0]), 1, 1, 0)
      },
    ],
    vec![],
  );

  assert!(ui_overlay.images[&ATLAS].pixels.iter().all(|value| *value == 0));
  assert!(ui_overlay.changed.is_empty());
}

#[test]
fn released_gpu_takes_every_image_and_the_ui_overlay_again() {
  let mut ui_overlay: ViewportUiOverlay = ViewportUiOverlay::default();

  change(&mut ui_overlay, vec![create_set(None, 8, 2, 0)], vec![]);
  ui_overlay.set(RenderUiOverlay::default());
  ui_overlay.changed.clear();
  ui_overlay.is_ui_overlay_changed = false;
  ui_overlay.release_gpu();

  assert!(ui_overlay.is_ui_overlay_changed);
  assert_eq!(ui_overlay.changed[&ATLAS], UiOverlayRegion::new(0, 0, 8, 2));
}

#[test]
fn ui_overlay_is_sent_once_it_holds_a_mesh() {
  let mut ui_overlay: ViewportUiOverlay = ViewportUiOverlay::default();

  change(&mut ui_overlay, vec![create_set(None, 1, 1, 0)], vec![]);
  assert!(!ui_overlay.is_sent(), "a texture alone draws nothing");

  ui_overlay.set(RenderUiOverlay {
    meshes: vec![RenderUiOverlayMesh::default()],
  });
  assert!(ui_overlay.is_sent());
  assert!(!ui_overlay.is_drawn(), "sent, it is drawn once uploaded");
}

#[test]
fn freed_texture_goes_with_its_image() {
  let mut ui_overlay: ViewportUiOverlay = ViewportUiOverlay::default();

  change(&mut ui_overlay, vec![create_set(None, 1, 1, 0)], vec![ATLAS]);

  assert!(ui_overlay.images.is_empty());
  assert!(ui_overlay.changed.contains_key(&ATLAS));
}
