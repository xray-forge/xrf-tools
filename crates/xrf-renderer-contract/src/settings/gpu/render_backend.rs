use serde::{Deserialize, Serialize};
use xrf_env_flags::EnvFlags;
use xrf_setting_schema::SettingSchema;

/// Graphics API the renderer draws with.
///
/// It lists the backends of every platform, so settings and reports read the same everywhere; [`Self::ALL`] holds those
/// of this platform. The default is the first of them.
///
/// Metal is experimental, as no CI job builds or tests it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderBackend {
  /// Direct3D 12, on Windows only.
  #[cfg_attr(not(target_vendor = "apple"), default)]
  D3d12,
  /// Vulkan, on every system but Apple's.
  Vulkan,
  /// Metal, on Apple's systems only; experimental.
  #[cfg_attr(target_vendor = "apple", default)]
  Metal,
}

impl RenderBackend {
  /// Backends this platform builds, in the order they are tried when the requested one cannot start.
  #[cfg(not(target_vendor = "apple"))]
  pub const ALL: &'static [Self] = &[Self::D3d12, Self::Vulkan];
  /// Backends this platform builds: Metal only.
  ///
  /// wgpu has no D3D12 on Apple platforms, and Vulkan would need MoltenVK's portability layer, which the workspace
  /// leaves off.
  #[cfg(target_vendor = "apple")]
  pub const ALL: &'static [Self] = &[Self::Metal];

  /// Returns the backend named by the environment, else the settings' `chosen`, or `None` for automatic.
  pub fn get_asked(chosen: Option<Self>) -> Option<Self> {
    Self::get_forced().or(chosen)
  }

  /// Returns the backend to start with: the requested one if this platform builds it, else the first in `ALL`.
  pub fn get_preferred(asked: Option<Self>) -> Self {
    asked.filter(|it| it.is_built()).unwrap_or(Self::ALL[0])
  }

  /// Returns whether this platform builds the backend, so the renderer can try it.
  pub fn is_built(self) -> bool {
    Self::ALL.contains(&self)
  }

  /// Returns the backend named by `XRF_RENDER_BACKEND`, which overrides the settings, or `None` when it is unset.
  ///
  /// The variable is read each time a context starts.
  pub fn get_forced() -> Option<Self> {
    match EnvFlags::RENDER_BACKEND.read_choice()? {
      "vulkan" => Some(Self::Vulkan),
      "metal" => Some(Self::Metal),
      _ => Some(Self::D3d12),
    }
  }

  /// Returns the backends to try, the preferred one first and the rest in the order of `ALL`.
  pub fn list_tried(asked: Option<Self>) -> Vec<Self> {
    let preferred: Self = Self::get_preferred(asked);

    std::iter::once(preferred)
      .chain(Self::ALL.iter().copied().filter(|backend| *backend != preferred))
      .collect()
  }

  /// Returns the wgpu flag of this backend alone.
  pub fn to_backends(self) -> wgpu::Backends {
    match self {
      Self::D3d12 => wgpu::Backends::DX12,
      Self::Vulkan => wgpu::Backends::VULKAN,
      Self::Metal => wgpu::Backends::METAL,
    }
  }

  pub fn get_label(self) -> &'static str {
    match self {
      Self::D3d12 => "D3D12",
      Self::Vulkan => "Vulkan",
      Self::Metal => "Metal",
    }
  }
}
