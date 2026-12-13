use crate::host::overlay_build::OverlayBuild;
use crate::host::overlay_frame::OverlayFrame;
use crate::host::overlay_host::OverlayHost;
use crate::host::overlay_setup::OverlaySetup;
use crate::part::overlay_image::OverlayImage;
use crate::part::overlay_image_lease::OverlayImageLease;
use crate::part::overlay_images::OverlayImages;
use crate::part::overlay_loading::OverlayLoading;
use crate::tests::fixtures::{EmptyContent, VIEW};

fn create_image(width: u32, height: u32) -> OverlayImage {
  OverlayImage {
    width,
    height,
    rgba: vec![200; (width * height * 4) as usize],
  }
}

/// Whether egui's texture loader stands ready with the image at `uri`, of `size` pixels.
fn is_ready(context: &egui::Context, uri: &str, size: [f32; 2]) -> bool {
  matches!(
    context.try_load_texture(uri, egui::TextureOptions::LINEAR, egui::SizeHint::default()),
    Ok(egui::load::TexturePoll::Ready { texture }) if texture.size == egui::Vec2::from(size)
  )
}

#[test]
fn serves_an_image_while_leased_under_a_uri_of_its_own_and_frees_it_let_go() {
  let context: egui::Context = egui::Context::default();
  let images: OverlayImages = OverlayImages::new(&context);
  let first: OverlayImageLease = images.lease("save", &create_image(4, 2)).expect("a lease");
  let second: OverlayImageLease = images.lease("save", &create_image(2, 2)).expect("a lease");

  assert!(first.get_uri().starts_with(OverlayImages::SCHEME));
  assert_ne!(first.get_uri(), second.get_uri());
  assert_eq!(images.count(), 2);
  assert!(is_ready(&context, first.get_uri(), [4.0, 2.0]));
  assert!(is_ready(&context, second.get_uri(), [2.0, 2.0]));

  let uri: String = first.get_uri().to_owned();

  drop(first);

  assert_eq!(images.count(), 1);
  assert!(
    context
      .try_load_texture(&uri, egui::TextureOptions::LINEAR, egui::SizeHint::default())
      .is_err()
  );
  assert!(is_ready(&context, second.get_uri(), [2.0, 2.0]));
}

#[test]
fn leases_no_image_whose_pixels_do_not_fill_its_size() {
  let images: OverlayImages = OverlayImages::new(&egui::Context::default());
  let short: OverlayImage = OverlayImage {
    rgba: vec![0; 7],
    ..create_image(2, 1)
  };

  assert!(images.lease("short", &short).is_none());
  assert!(images.lease("empty", &create_image(0, 0)).is_none());
  assert_eq!(images.count(), 0);
}

/// The loading view's picture is uploaded with the load's first frame and freed with the first frame without one.
#[test]
fn uploads_the_loading_picture_with_the_load_and_frees_it_after() {
  let mut host: OverlayHost = OverlayHost::new(OverlaySetup::default());
  let loading: OverlayLoading = OverlayLoading {
    title: String::from("Loading zaton"),
    detail: String::new(),
    progress: 0.5,
  };

  host.set_loading_picture(&create_image(8, 4));

  let loaded: OverlayFrame = host.build(
    OverlayBuild {
      loading: Some(&loading),
      ..OverlayBuild::over(VIEW)
    },
    &mut EmptyContent,
  );

  assert!(
    loaded
      .textures
      .set
      .iter()
      .any(|texture| (texture.width, texture.height) == (8, 4))
  );
  assert_eq!(host.get_images().count(), 1);

  let played: OverlayFrame = host.build(OverlayBuild::over(VIEW), &mut EmptyContent);

  assert_eq!(host.get_images().count(), 0);
  assert!(!played.textures.free.is_empty());
}
