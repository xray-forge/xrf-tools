use std::sync::Arc;

use xrf_collections::HashMap;

use crate::scene::texture::streaming::texture_footprint::TextureFootprint;
use crate::scene::texture::streaming::texture_streaming_bounds::TextureStreamingBounds;
use crate::scene::texture::streaming::texture_streaming_surface::TextureStreamingSurface;
use crate::scene::texture::streaming::texture_streaming_use::TextureStreamingUse;
use crate::scene::texture::streaming::texture_streaming_view::TextureStreamingView;

/// Level's geometry as the streamer sees it, with the views that show it, read on a loader thread.
pub(crate) struct TextureStreamingScene {
  pub sectors: Vec<Arc<[TextureStreamingBounds]>>,
  /// Surfaces by their row; one of a model lists no textures.
  pub surfaces: Arc<Vec<TextureStreamingSurface>>,
  pub views: Vec<TextureStreamingView>,
}

impl TextureStreamingScene {
  /// Lowers the `footprints`, by texture slot, to those the views have on the scene's surfaces.
  pub(crate) fn measure(&self, footprints: &mut HashMap<u32, TextureFootprint>) {
    let mut surfaces: Vec<TextureFootprint> = vec![TextureFootprint::NONE; self.surfaces.len()];

    for bounds in self.sectors.iter().flat_map(|sector| sector.iter()) {
      let Some(surface) = surfaces.get_mut(bounds.surface as usize) else {
        continue;
      };

      for view in &self.views {
        *surface = surface.min(view.measure(bounds));
      }
    }

    for (surface, footprint) in self.surfaces.iter().zip(surfaces) {
      for TextureStreamingUse { slot, tiling } in surface.list_uses() {
        let held: &mut TextureFootprint = footprints.entry(slot).or_insert(TextureFootprint::NONE);

        *held = held.min(footprint.scaled(tiling));
      }
    }
  }
}
