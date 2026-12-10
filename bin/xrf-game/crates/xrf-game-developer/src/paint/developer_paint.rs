use xrf_renderer_contract::{
  RenderRect, RenderUiOverlay, RenderUiOverlayMesh, RenderUiOverlayTexture, RenderUiOverlayTextureId,
  RenderUiOverlayTextures, RenderUiOverlayVertex,
};

/// Converts egui output for the renderer UI overlay: device-pixel meshes and ordered texture changes.
pub(crate) struct DeveloperPaint;

impl DeveloperPaint {
  /// Creates the UI overlay from tessellated `primitives` at `pixels_per_point`; paint callbacks and clears are not
  /// supported (none are created).
  pub(crate) fn create_ui_overlay(primitives: Vec<egui::ClippedPrimitive>, pixels_per_point: f32) -> RenderUiOverlay {
    RenderUiOverlay {
      meshes: primitives
        .into_iter()
        .filter_map(|clipped| match clipped.primitive {
          egui::epaint::Primitive::Mesh(mesh) => Some(RenderUiOverlayMesh {
            clip: Self::create_clip(clipped.clip_rect, pixels_per_point),
            texture: Self::create_texture_id(mesh.texture_id),
            vertices: mesh
              .vertices
              .iter()
              .map(|vertex| RenderUiOverlayVertex {
                position: [vertex.pos.x * pixels_per_point, vertex.pos.y * pixels_per_point],
                uv: [vertex.uv.x, vertex.uv.y],
                color: vertex.color.to_array(),
              })
              .collect(),
            indices: mesh.indices,
          }),
          egui::epaint::Primitive::Callback(_) | egui::epaint::Primitive::Clear(_) => None,
        })
        .collect(),
    }
  }

  /// Converts egui texture changes, keeping each texture's change order and sorting textures by id, since egui's hash
  /// maps do not repeat.
  pub(crate) fn create_textures(mut delta: egui::TexturesDelta) -> RenderUiOverlayTextures {
    let mut set: Vec<(egui::TextureId, egui::epaint::ImageDelta)> = std::mem::take(&mut delta.set)
      .into_iter()
      .flat_map(|(id, deltas)| deltas.into_iter().map(move |delta| (id, delta)))
      .collect();
    let mut free: Vec<RenderUiOverlayTextureId> = std::mem::take(&mut delta.free)
      .into_iter()
      .map(Self::create_texture_id)
      .collect();

    // Stable, so one texture's patches keep the order egui gave them.
    set.sort_by_key(|(id, _)| Self::create_texture_id(*id));
    free.sort_unstable();

    RenderUiOverlayTextures {
      set: set
        .into_iter()
        .map(|(id, delta)| Self::create_texture(id, &delta))
        .collect(),
      free,
    }
  }

  /// Maps egui managed textures to even ids and user textures to odd ids, so they never collide.
  fn create_texture_id(id: egui::TextureId) -> RenderUiOverlayTextureId {
    match id {
      egui::TextureId::Managed(id) => RenderUiOverlayTextureId(id << 1),
      egui::TextureId::User(id) => RenderUiOverlayTextureId((id << 1) | 1),
    }
  }

  fn create_texture(id: egui::TextureId, delta: &egui::epaint::ImageDelta) -> RenderUiOverlayTexture {
    let egui::ImageData::Color(image) = &delta.image;

    RenderUiOverlayTexture {
      id: Self::create_texture_id(id),
      origin: delta.pos.map(|[x, y]| [x as u32, y as u32]),
      width: image.width() as u32,
      height: image.height() as u32,
      pixels: image.pixels().iter().flat_map(|pixel| pixel.to_array()).collect(),
      is_nearest: delta.options.magnification == egui::TextureFilter::Nearest,
    }
  }

  /// Converts a clip rect in points to device pixels, rounded outward so nothing inside is cut.
  fn create_clip(rect: egui::Rect, pixels_per_point: f32) -> RenderRect {
    let left: f32 = (rect.min.x * pixels_per_point).floor().max(0.0);
    let top: f32 = (rect.min.y * pixels_per_point).floor().max(0.0);
    let right: f32 = (rect.max.x * pixels_per_point).ceil().max(left);
    let bottom: f32 = (rect.max.y * pixels_per_point).ceil().max(top);

    RenderRect {
      x: left as i32,
      y: top as i32,
      width: (right - left) as u32,
      height: (bottom - top) as u32,
    }
  }
}
