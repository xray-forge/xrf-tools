use xrf_math::glam::{Vec2, Vec4};
use xrf_renderer_contract::{RenderCameraSettings, RenderImageCorrections, RenderRect};
use xrf_renderer_core::ShaderStruct;

use crate::feature::image::present::present_frame::PresentFrame;
use crate::feature::page::present_marks::PresentMarks;

/// Uniform of the present pass and the overlays drawn over it, matching WGSL's `Present`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Present")]
pub(crate) struct PresentUniform {
  /// Index of the debug view, zero for the finished scene.
  pub view: u32,
  /// One when ambient occlusion was drawn this frame.
  pub is_occluded: u32,
  /// One when the shown frame is the upscaled one.
  pub is_upscaled: u32,
  /// Device pixels per CSS pixel of the viewport's layout, in which overlay sizes are given.
  pub scale: f32,
  /// Top left corner of the viewport in the window, and its size, in pixels.
  pub origin: Vec2,
  pub size: Vec2,
  /// Exposure, gamma and saturation of `img_corrections`, then the fade to black while the camera's host covers a jump;
  /// the next field is the grading colour.
  pub corrections: Vec4,
  pub grading: Vec4,
  /// Outline colour of the selection, with `w` one while something is selected.
  pub selection: Vec4,
  /// One when helpers marked models this frame, which are tinted and outlined in their colours, then one when
  /// everything neither marked nor selected fades.
  pub marks: Vec4,
  /// `PresentUniform::BLOOM_ENGINE` to add the engine's bloom to the scene, `PresentUniform::BLOOM_MIP_CHAIN` to screen
  /// the mip-chain bloom over the frame, or zero for none.
  pub is_bloomed: u32,
  /// One when indirect light was gathered this frame.
  pub is_indirect: u32,
  /// One when reflections were traced this frame; the next field is the drawn pixels per side of a traced pixel.
  pub is_reflected: u32,
  pub reflection_ratio: f32,
  /// Display of the scene (`DisplayMode`, numbered as in `common/display_transform`), then linear lighting's contrast
  /// and saturation, and the transform's lift (`DisplayMode::get_lift`).
  pub display: Vec4,
  /// RCAS's sharpness of the shown image, zero for none; the rest is unused.
  pub sharpening: Vec4,
  /// Inputs of the debug views: the distance in metres within which grass cards cast sun shadows, marked by the
  /// cascades view, or zero; the rest is unused.
  pub inspect: Vec4,
  /// Film grain of the camera (`RenderCameraSettings`): its strength, zero for none, its size in pixels, and its frame
  /// number.
  pub grain: Vec4,
}

impl PresentUniform {
  /// Values of `is_bloomed` for the engine's bloom and for the mip chain.
  pub(crate) const BLOOM_ENGINE: u32 = 1;
  pub(crate) const BLOOM_MIP_CHAIN: u32 = 2;
  /// Number of frames before the grain repeats, small enough for a float to hold exactly.
  const GRAIN_FRAMES: u32 = 1 << 16;

  /// Creates the present of a `frame` with its image `corrections`, which the settings' schema keeps in the engine's
  /// ranges.
  pub(crate) fn new(frame: PresentFrame, corrections: &RenderImageCorrections) -> Self {
    let [r, g, b] = corrections.grading;
    let output: RenderRect = frame.output;

    Self {
      corrections: Vec4::new(
        corrections.exposure,
        corrections.gamma,
        corrections.saturation,
        frame.fade,
      ),
      grading: Vec4::new(r, g, b, 0.0),
      view: frame.view.get_index(),
      is_occluded: u32::from(frame.is_occluded),
      is_upscaled: u32::from(frame.is_upscaled),
      scale: frame.scale,
      origin: Vec2::new(output.x as f32, output.y as f32),
      size: Vec2::new(output.width as f32, output.height as f32),
      selection: frame.selection.map_or(Vec4::ZERO, |[r, g, b]| Vec4::new(r, g, b, 1.0)),
      marks: Vec4::ZERO,
      is_bloomed: if frame.is_bloomed { Self::BLOOM_ENGINE } else { 0 },
      is_indirect: u32::from(frame.is_indirect),
      is_reflected: u32::from(frame.reflection_ratio.is_some()),
      reflection_ratio: frame.reflection_ratio.unwrap_or(1) as f32,
      display: Vec4::ZERO,
      sharpening: Vec4::ZERO,
      inspect: Vec4::ZERO,
      grain: Vec4::ZERO,
    }
  }

  /// Returns the uniform with the scene shown by `display` (`DisplayMode::get_display`).
  pub(crate) fn with_display(self, display: Vec4) -> Self {
    Self { display, ..self }
  }

  /// Returns the uniform with the shown image sharpened by RCAS at `sharpness`, or as it is for zero.
  pub(crate) fn with_sharpness(self, sharpness: f32) -> Self {
    Self {
      sharpening: Vec4::new(sharpness, 0.0, 0.0, 0.0),
      ..self
    }
  }

  /// Returns the uniform with the cascades view marking the `reach` in metres of the grass cards' sun shadows, if they
  /// cast any.
  pub(crate) fn with_grass_reach(self, reach: Option<f32>) -> Self {
    Self {
      inspect: Vec4::new(reach.unwrap_or(0.0), 0.0, 0.0, 0.0),
      ..self
    }
  }

  /// Returns the uniform with the models marked by helpers tinted and outlined, and the rest faded, as `marks` asks.
  pub(crate) fn with_marks(self, marks: PresentMarks) -> Self {
    Self {
      marks: Vec4::new(
        f32::from(u8::from(marks.is_marked)),
        f32::from(u8::from(marks.is_rest_faded)),
        0.0,
        0.0,
      ),
      ..self
    }
  }

  /// Returns the uniform with the mip-chain bloom in place of the engine's.
  pub(crate) fn with_mip_chain_bloom(self) -> Self {
    Self {
      is_bloomed: Self::BLOOM_MIP_CHAIN,
      ..self
    }
  }

  /// Returns the uniform with `camera`'s film grain for `frame`, or none when it is off.
  pub(crate) fn with_grain(self, camera: &RenderCameraSettings, frame: u32) -> Self {
    if !camera.is_grained {
      return self;
    }

    Self {
      grain: Vec4::new(
        camera.grain_strength,
        camera.grain_size,
        (frame % Self::GRAIN_FRAMES) as f32,
        0.0,
      ),
      ..self
    }
  }

  /// Returns the uniform for a screenshot of `size` pixels, without the selection's outline and the helpers' marks and
  /// fading.
  pub(crate) fn for_screenshot(self, size: (u32, u32)) -> Self {
    Self {
      marks: Vec4::ZERO,
      ..self.for_helped_screenshot(size)
    }
  }

  /// Returns the uniform for a screenshot of `size` pixels with the helpers' marks and fading, but without the
  /// selection's outline.
  pub(crate) fn for_helped_screenshot(self, (width, height): (u32, u32)) -> Self {
    Self {
      origin: Vec2::ZERO,
      size: Vec2::new(width as f32, height as f32),
      selection: Vec4::ZERO,
      ..self
    }
  }
}
