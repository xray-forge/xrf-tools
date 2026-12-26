use std::time::Duration;

use xrf_math::glam::Mat4;

/// Inputs of one frame for DLSS ray reconstruction: super resolution's, and guides describing each pixel's surface.
pub struct DlssRayInputs<'a> {
  /// Rendered frame in exposed linear light, at the render size.
  pub color: &'a wgpu::TextureView,
  /// Reversed depth: one at the near plane.
  pub depth: &'a wgpu::TextureView,
  /// Motion of each pixel back to its position in the previous frame, at the render size; `motion_scale` converts it to
  /// render pixels.
  pub motion: &'a wgpu::TextureView,
  pub motion_scale: [f32; 2],
  /// Share of light each surface scatters diffusely.
  pub diffuse_albedo: &'a wgpu::TextureView,
  /// Share of the surrounding light each surface reflects: its environment BRDF over its reflectance.
  pub specular_albedo: &'a wgpu::TextureView,
  /// World normal of each surface, with linear roughness in the fourth channel.
  pub normals: &'a wgpu::TextureView,
  /// Distance each surface's reflection ray travelled to its hit, in metres.
  pub specular_hit_distance: &'a wgpu::TextureView,
  /// Distance each surface's indirect light ray travelled to its hit, in metres; `None` when indirect light is not
  /// traced.
  pub diffuse_hit_distance: Option<&'a wgpu::TextureView>,
  /// Frame before and after its transparent layers (water, glass, particles, rain), at the render size.
  ///
  /// They let the network separate those layers from what it reconstructs; `None` leaves them in the frame.
  pub transparency: Option<(&'a wgpu::TextureView, &'a wgpu::TextureView)>,
  /// Unjittered world-to-view matrix, used with `view_to_clip` to place the hit distances.
  pub world_to_view: Mat4,
  pub view_to_clip: Mat4,
  /// Offset of this frame's samples within their pixels, in render pixels.
  pub jitter: [f32; 2],
  /// Render size in pixels, within the reconstructor's range.
  pub render: (u32, u32),
  /// Storage texture DLSS writes the reconstructed frame to, at the output size.
  pub output: &'a wgpu::TextureView,
  /// Whether to discard the history, on the first frame or after a cut.
  pub is_reset: bool,
  /// Time since the previous frame, from which DLSS gets the motion's speed when it decides how much to denoise.
  pub frame_time: Duration,
  /// Scale already applied to the frame's colour, one for none.
  ///
  /// DLSS divides it out, so a history kept at another frame's scale still matches.
  pub pre_exposure: f32,
}

impl DlssRayInputs<'_> {
  /// Returns the views NGX reads.
  #[cfg(xrf_dlss_sdk)]
  pub(crate) fn get_read(&self) -> Vec<&wgpu::TextureView> {
    let mut views: Vec<&wgpu::TextureView> = vec![
      self.color,
      self.depth,
      self.motion,
      self.diffuse_albedo,
      self.specular_albedo,
      self.normals,
      self.specular_hit_distance,
    ];

    views.extend(self.diffuse_hit_distance);
    views.extend(
      self
        .transparency
        .into_iter()
        .flat_map(|(before, after)| [before, after]),
    );

    views
  }
}
