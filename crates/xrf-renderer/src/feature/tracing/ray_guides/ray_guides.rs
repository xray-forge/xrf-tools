use xrf_renderer_core::GraphTexture;

/// Guides DLSS ray reconstruction reads beside the frame, at the frame's size.
#[derive(Clone, Copy)]
pub(crate) struct RayGuides {
  /// Surface colour the frame lights with, decoded under linear lighting while the G-buffer holds it encoded. NVIDIA
  /// asks for linear albedo guides (Streamline's ray reconstruction guide, §4.1.1).
  pub diffuse_albedo: GraphTexture,
  pub specular_albedo: GraphTexture,
  /// World normal, with the linear roughness in the fourth channel.
  pub normals: GraphTexture,
  pub hit_distance: GraphTexture,
  /// Distance each pixel's indirect light ray went, when the indirect light is traced.
  pub diffuse_hit_distance: Option<GraphTexture>,
  /// Frame before its transparent layers (water, translucent surfaces, particles) and after the rain, when both are
  /// kept.
  pub transparency: Option<[GraphTexture; 2]>,
}
