use wgpu::hal::api::Dx12;
use windows_core::Interface;
use xrf_error::{XrfError, XrfResult};

use crate::ngx::bindings::ID3D12Resource;

/// A texture as NGX reads or writes it on D3D12, as named operations.
pub(crate) struct NgxD3d12Resource;

impl NgxD3d12Resource {
  /// A texture view's texture as NGX reads or writes it on D3D12: its resource, which NGX makes its own views of.
  ///
  /// # Errors
  ///
  /// Returns an error where the GPU never made the texture, as when it was out of memory.
  ///
  /// # Safety
  ///
  /// The texture is a D3D12 one, alive while NGX records with the resource.
  pub(crate) unsafe fn of(view: &wgpu::TextureView) -> XrfResult<*mut ID3D12Resource> {
    // SAFETY: the caller's contract keeps the resource alive while NGX holds its pointer; it is only read here.
    let resource: Option<*mut ID3D12Resource> = unsafe {
      view
        .texture()
        .as_hal::<Dx12>()
        .map(|texture| texture.raw_resource().as_raw().cast())
    };

    resource.ok_or_else(|| XrfError::internal("the GPU never made a texture of the frame"))
  }
}
