use xrf_env_flags::{EnvFlags, SwitchFlag};

/// wgpu instance flags for the renderer's device and the ray query device.
///
/// An application leaves the graphics API's validation layer and debug markers off in every build, because the D3D12
/// debug layer checks each command list at submission and slows every frame. wgpu's own API checks run either way.
///
/// wgpu also checks the arguments of every indirect draw and dispatch, in a GPU pass before each. Only builds with debug
/// assertions keep it: there a bad count draws nothing, while without the check its behavior is undefined.
/// `WGPU_VALIDATION_INDIRECT_CALL` switches it in any build.
///
/// `WGPU_VALIDATION` turns the layer on for work below wgpu (its hal, DLSS, ray queries), and `WGPU_DEBUG` turns on the
/// markers for a graphics debugger's capture. Tests keep wgpu's flags for the build, so a debug build's tests run under
/// the layer.
pub struct GpuInstanceFlags;

impl GpuInstanceFlags {
  /// Flags of an application with no switch set: the indirect call check with debug assertions, nothing without.
  pub const DEFAULT: wgpu::InstanceFlags = if cfg!(debug_assertions) {
    wgpu::InstanceFlags::VALIDATION_INDIRECT_CALL
  } else {
    wgpu::InstanceFlags::empty()
  };

  /// Reads an application's flags: [`Self::DEFAULT`] with wgpu's environment switches applied.
  pub fn read() -> wgpu::InstanceFlags {
    Self::apply_switches(Self::DEFAULT, SwitchFlag::read_switch)
  }

  /// Reads a test's flags: wgpu's flags for the build, with its environment switches applied.
  ///
  /// A debug build has the validation layer and markers on.
  pub fn read_for_tests() -> wgpu::InstanceFlags {
    Self::apply_switches(wgpu::InstanceFlags::from_build_config(), SwitchFlag::read_switch)
  }

  /// Returns `flags` with each wgpu switch that `read` finds set turned on or off.
  pub(crate) fn apply_switches(
    mut flags: wgpu::InstanceFlags,
    read: impl Fn(&SwitchFlag) -> Option<bool>,
  ) -> wgpu::InstanceFlags {
    for (switch, flag) in [
      (EnvFlags::WGPU_VALIDATION, wgpu::InstanceFlags::VALIDATION),
      (EnvFlags::WGPU_DEBUG, wgpu::InstanceFlags::DEBUG),
      (
        EnvFlags::WGPU_DISCARD_HAL_LABELS,
        wgpu::InstanceFlags::DISCARD_HAL_LABELS,
      ),
      (
        EnvFlags::WGPU_ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER,
        wgpu::InstanceFlags::ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER,
      ),
      (
        EnvFlags::WGPU_GPU_BASED_VALIDATION,
        wgpu::InstanceFlags::GPU_BASED_VALIDATION,
      ),
      (
        EnvFlags::WGPU_VALIDATION_INDIRECT_CALL,
        wgpu::InstanceFlags::VALIDATION_INDIRECT_CALL,
      ),
      (
        EnvFlags::WGPU_STRICT_WEBGPU_COMPLIANCE,
        wgpu::InstanceFlags::STRICT_WEBGPU_COMPLIANCE,
      ),
    ] {
      if let Some(is_on) = read(&switch) {
        flags.set(flag, is_on);
      }
    }

    flags
  }
}
