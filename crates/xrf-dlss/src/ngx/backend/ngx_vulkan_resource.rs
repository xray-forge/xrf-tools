use ash::vk::{ImageAspectFlags, ImageSubresourceRange, REMAINING_ARRAY_LAYERS, REMAINING_MIP_LEVELS};
use wgpu::hal::api::Vulkan;
use xrf_error::{XrfError, XrfResult};

use crate::ngx::bindings::*;

/// Conversion of a texture view to the resource NGX takes on Vulkan.
pub(crate) struct NgxVulkanResource;

impl NgxVulkanResource {
  /// Returns NGX's description of a texture view on Vulkan: its image, range, format, size and whether it is bound as
  /// storage.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU never created the texture, for example when it was out of memory.
  ///
  /// # Safety
  ///
  /// The view and its texture are Vulkan ones, alive while NGX records with the resource.
  pub(crate) unsafe fn of(view: &wgpu::TextureView, adapter: &wgpu::Adapter) -> XrfResult<NVSDK_NGX_Resource_VK> {
    let texture: &wgpu::Texture = view.texture();
    let refuse = || XrfError::internal("the GPU never made a texture of the frame");
    // Each handle is taken in a statement of its own: a hal guard holds wgpu's lock until it drops, and two at once
    // are a recursive read lock.
    // SAFETY: the handles are only read, and the caller's contract keeps the view and texture alive while NGX uses
    // them.
    let image_view: ash::vk::ImageView = unsafe { view.as_hal::<Vulkan>().ok_or_else(refuse)?.raw_handle() };
    // SAFETY: as above.
    let image: ash::vk::Image = unsafe { texture.as_hal::<Vulkan>().ok_or_else(refuse)?.raw_handle() };
    // SAFETY: the raw adapter only maps a format; nothing of it is kept.
    let format: ash::vk::Format = unsafe { adapter.as_hal::<Vulkan>() }
      .expect("DLSS runs on a Vulkan adapter")
      .texture_format_as_raw(texture.format());
    let range: ImageSubresourceRange = ImageSubresourceRange {
      aspect_mask: if texture.format().has_color_aspect() {
        ImageAspectFlags::COLOR
      } else {
        ImageAspectFlags::DEPTH
      },
      base_mip_level: 0,
      level_count: REMAINING_MIP_LEVELS,
      base_array_layer: 0,
      layer_count: REMAINING_ARRAY_LAYERS,
    };

    // SAFETY: NGX only packs the handles into the resource it answers, which the caller's contract keeps valid.
    Ok(unsafe {
      NVSDK_NGX_Create_ImageView_Resource_VK(
        image_view,
        image,
        range,
        format,
        texture.width(),
        texture.height(),
        texture.usage().contains(wgpu::TextureUsages::STORAGE_BINDING),
      )
    })
  }
}
