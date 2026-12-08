use xrf_env_flags::{EnvFlags, SwitchFlag};

/// The wgpu instance flags a GPU user starts with: the renderer's device, in the game and the editor, and the ray query
/// device.
///
/// An application leaves the graphics API's validation layer and debug markers off in every build, as wgpu does in a
/// release build: the D3D12 debug layer checks each command list as it is submitted, which slows a debug build's every
/// frame and its slowest most. wgpu's own API checks run either way. `WGPU_VALIDATION` turns the layer on for work
/// below wgpu (its hal, DLSS, ray queries), `WGPU_DEBUG` the markers for a graphics debugger's capture. Tests keep
/// wgpu's own flags for the build, so the layer checks every call a debug build's tests make.
pub struct GpuInstanceFlags;

impl GpuInstanceFlags {
  /// The flags an application starts with where no switch is set: wgpu's own for a release build, in every build.
  pub const DEFAULT: wgpu::InstanceFlags = wgpu::InstanceFlags::VALIDATION_INDIRECT_CALL;

  /// The flags an application starts with: the default with each of wgpu's switches set in the environment applied,
  /// read as any xrf switch.
  pub fn read() -> wgpu::InstanceFlags {
    Self::apply_switches(Self::DEFAULT, SwitchFlag::read_switch)
  }

  /// The flags a test starts with: wgpu's own for the build, the validation layer and markers in a debug build, with
  /// the switches applied as [`Self::read`] applies them.
  pub fn read_for_tests() -> wgpu::InstanceFlags {
    Self::apply_switches(wgpu::InstanceFlags::from_build_config(), SwitchFlag::read_switch)
  }

  /// `flags` with each wgpu switch `read` answers for turned on or off as it answers.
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
