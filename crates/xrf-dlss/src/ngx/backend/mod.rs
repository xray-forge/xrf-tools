//! Graphics APIs NGX runs on: detecting a device's API, passing textures to NGX, and Vulkan's extensions.

pub(crate) mod ngx_api;
#[cfg(windows)]
pub(crate) mod ngx_d3d12_resource;
pub(crate) mod ngx_vulkan_extensions;
pub(crate) mod ngx_vulkan_resource;
