use crate::window::window_swapchain::WindowSwapchain;

// The present writes display-encoded eight-bit values.
#[test]
fn takes_an_eight_bit_unorm_format_the_surface_offers() {
  let offered = [
    wgpu::TextureFormat::Bgra8UnormSrgb,
    wgpu::TextureFormat::Rgba8Unorm,
    wgpu::TextureFormat::Bgra8Unorm,
  ];

  assert_eq!(
    WindowSwapchain::choose_format(&offered).unwrap(),
    wgpu::TextureFormat::Bgra8Unorm
  );
  assert_eq!(
    WindowSwapchain::choose_format(&offered[..2]).unwrap(),
    wgpu::TextureFormat::Rgba8Unorm
  );
}

// sRGB would encode twice; ten-bit or half-float would dither at the wrong step.
#[test]
fn refuses_a_surface_offering_no_format_the_present_writes_for() {
  let offered = [wgpu::TextureFormat::Bgra8UnormSrgb, wgpu::TextureFormat::Rgb10a2Unorm];
  let error: String = WindowSwapchain::choose_format(&offered).unwrap_err().to_string();

  assert!(
    error.contains("Bgra8UnormSrgb") && error.contains("Rgb10a2Unorm"),
    "{error}"
  );
  assert!(WindowSwapchain::choose_format(&[]).is_err());
}
