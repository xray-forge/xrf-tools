use xrf_math::glam::Vec4;
use xrf_renderer_contract::RenderImageCorrections;

use crate::feature::image::present::present_frame::PresentFrame;
use crate::feature::image::present::present_uniform::PresentUniform;

// The view's options reach the present held to the engine's ranges (the contract's schema tests), so it packs them as
// they stand.
#[test]
fn packs_the_corrections_as_the_view_holds_them() {
  let corrections: RenderImageCorrections = RenderImageCorrections {
    exposure: 1.2,
    gamma: 1.4,
    saturation: 1.05,
    grading: [0.5, 0.25, 0.0],
  };

  let present: PresentUniform = PresentUniform::new(PresentFrame::default(), &corrections);

  assert_eq!(present.corrections, Vec4::new(1.2, 1.4, 1.05, 0.0));
  assert_eq!(present.grading, Vec4::new(0.5, 0.25, 0.0, 0.0));
}

// A host's cover over a jump reaches the present beside the corrections, which `fs_present` fades the whole frame by.
#[test]
fn packs_the_frames_fade_beside_the_corrections() {
  let present: PresentUniform = PresentUniform::new(
    PresentFrame {
      fade: 0.75,
      ..PresentFrame::default()
    },
    &RenderImageCorrections::default(),
  );

  assert!((present.corrections.w - 0.75).abs() < 1e-6);
}
