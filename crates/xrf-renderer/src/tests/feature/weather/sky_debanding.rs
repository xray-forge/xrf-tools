use xrf_renderer_contract::{RenderDebandingMode, RenderDebandingSettings, RenderViewOptions};

use crate::feature::weather::sky::deband::sky_deband::SkyDeband;
use crate::feature::weather::sky::deband::sky_deband_copies::SkyDebandCopies;
use crate::scene::texture::weather_texture_upload::WeatherTextureUpload;
use crate::tests::support::test_context::create_test_context;

fn smoothed() -> RenderDebandingSettings {
  RenderDebandingSettings {
    mode: RenderDebandingMode::Smoothed,
  }
}

fn options_with(debanding: RenderDebandingSettings) -> RenderViewOptions {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.mode.is_lit = true;
  options.show.is_sky_visible = true;
  options.features.debanding = debanding;

  options
}

// Nothing is debanded under the engine's sky, without a sky, unlit or in wireframe.
#[test]
fn debands_only_a_sky_shown_lit_and_solid() {
  assert!(SkyDeband::is_asked(&options_with(smoothed())));
  assert!(!SkyDeband::is_asked(&options_with(RenderDebandingSettings::default())));

  for change in [
    |options: &mut RenderViewOptions| options.show.is_sky_visible = false,
    |options: &mut RenderViewOptions| options.mode.is_lit = false,
    |options: &mut RenderViewOptions| options.mode.is_wireframe = true,
  ] {
    let mut options: RenderViewOptions = options_with(smoothed());

    change(&mut options);

    assert!(!SkyDeband::is_asked(&options));
  }
}

/// Returns the texture and the smoothing of each keyframe's copy.
fn list_copies(copies: &SkyDebandCopies) -> [Option<(wgpu::Texture, bool)>; 2] {
  copies
    .list_drawn()
    .map(|copy| copy.map(|copy| (copy.sampled.texture().clone(), copy.is_due)))
}

fn picture(number: u64) -> Option<WeatherTextureUpload> {
  Some(WeatherTextureUpload { size: (16, 16), number })
}

// The weather passes from the first and second pictures to the second and a third, which loads some frames later.
#[test]
fn keeps_the_textures_of_the_copies_from_one_picture_to_the_next() {
  let Some(context) = create_test_context("to make the sky's copies") else {
    return;
  };
  let device: &wgpu::Device = &context.device;
  let mut copies: SkyDebandCopies = SkyDebandCopies::new(wgpu::TextureViewDimension::Cube);

  copies.prepare(device, [picture(1), picture(2)]);

  let [Some((first, true)), Some((second, true))] = list_copies(&copies) else {
    panic!("both pictures are smoothed at first");
  };

  copies.prepare(device, [picture(1), picture(2)]);
  assert_eq!(
    list_copies(&copies),
    [Some((first.clone(), false)), Some((second.clone(), false))]
  );

  copies.prepare(device, [picture(2), None]);
  assert_eq!(list_copies(&copies), [Some((second.clone(), false)), None]);

  copies.prepare(device, [picture(2), picture(3)]);
  assert_eq!(
    list_copies(&copies),
    [Some((second.clone(), false)), Some((first.clone(), true))]
  );

  copies.abandon_frame();
  copies.prepare(device, [picture(2), picture(3)]);
  assert_eq!(
    list_copies(&copies),
    [Some((second.clone(), false)), Some((first, true))],
    "smoothed again after a frame that was not submitted"
  );

  let larger: Option<WeatherTextureUpload> = Some(WeatherTextureUpload {
    size: (32, 32),
    number: 4,
  });

  copies.prepare(device, [picture(2), larger]);

  let [Some((kept, false)), Some((made, true))] = list_copies(&copies) else {
    panic!("only the larger picture is smoothed");
  };

  assert_eq!(kept, second);
  assert_eq!(made.width(), 32);
}
