use xrf_renderer_contract::RenderRect;
use xrf_renderer_core::{FrameGraph, GraphTexture, GraphTextureAccess};

use crate::frame::targets::texture_layer::TextureLayer;

/// Adds a pass that copies a whole texture into another of the same size.
pub(crate) fn add_texture_copy(
  graph: &mut FrameGraph<'_>,
  name: &'static str,
  source: GraphTexture,
  destination: GraphTexture,
) {
  graph
    .add_encoder_pass(name)
    .texture(source, GraphTextureAccess::CopySource)
    .texture(destination, GraphTextureAccess::CopyDestination)
    .record(move |context| {
      let (source, destination) = (context.get_texture(source), context.get_texture(destination));

      context.get_encoder().copy_texture_to_texture(
        source.texture.as_image_copy(),
        destination.texture.as_image_copy(),
        source.texture.size(),
      );
    });
}

/// Adds a pass that copies `rects` between two textures of the same size.
pub(crate) fn add_texture_rects_copy(
  graph: &mut FrameGraph<'_>,
  name: &'static str,
  source: GraphTexture,
  destination: GraphTexture,
  rects: Vec<RenderRect>,
) {
  graph
    .add_encoder_pass(name)
    .texture(source, GraphTextureAccess::CopySource)
    .texture(destination, GraphTextureAccess::CopyDestination)
    .record(move |context| {
      let (source, destination) = (context.get_texture(source), context.get_texture(destination));

      for rect in &rects {
        let origin: wgpu::Origin3d = wgpu::Origin3d {
          x: rect.x.cast_unsigned(),
          y: rect.y.cast_unsigned(),
          z: 0,
        };

        context.get_encoder().copy_texture_to_texture(
          wgpu::TexelCopyTextureInfo {
            origin,
            ..source.texture.as_image_copy()
          },
          wgpu::TexelCopyTextureInfo {
            origin,
            ..destination.texture.as_image_copy()
          },
          wgpu::Extent3d {
            width: rect.width,
            height: rect.height,
            depth_or_array_layers: 1,
          },
        );
      }
    });
}

/// Adds a pass that copies one whole layer of a layered texture into a layer of another with the same layer size.
pub(crate) fn add_layer_copy(
  graph: &mut FrameGraph<'_>,
  name: &'static str,
  source: TextureLayer,
  destination: TextureLayer,
) {
  graph
    .add_encoder_pass(name)
    .texture(source.texture, GraphTextureAccess::CopySource)
    .texture(destination.texture, GraphTextureAccess::CopyDestination)
    .record(move |context| {
      let (from, into) = (
        context.get_texture(source.texture),
        context.get_texture(destination.texture),
      );
      let size: wgpu::Extent3d = wgpu::Extent3d {
        depth_or_array_layers: 1,
        ..into.texture.size()
      };

      context.get_encoder().copy_texture_to_texture(
        TextureLayer::get_copy(from.texture, source.layer),
        TextureLayer::get_copy(into.texture, destination.layer),
        size,
      );
    });
}
