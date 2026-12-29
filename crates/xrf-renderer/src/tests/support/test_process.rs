use std::process::{Command, Output};

use xrf_env_flags::{EnvFlags, SwitchFlag};

/// Switches of the validation that keeps Direct3D 12 loaded after a process released its last device, and so hides a
/// use of the device after that.
pub(crate) const VALIDATION: [SwitchFlag; 2] = [EnvFlags::WGPU_VALIDATION, EnvFlags::WGPU_GPU_BASED_VALIDATION];

/// Runs the ignored test at `path`, a `module_path!` with the test's name, in a process of its own with the switches
/// in `off` turned off.
///
/// # Panics
///
/// Panics with the process's output when the test does not pass or the process crashes.
#[track_caller]
pub(crate) fn run_in_own_process(path: &str, off: &[SwitchFlag]) {
  let (_, test): (&str, &str) = path.split_once("::").expect("a path within the crate");
  let output: Output = Command::new(std::env::current_exe().expect("this executable"))
    .args([test, "--exact", "--ignored", "--test-threads=1"])
    .envs(off.iter().map(|switch| (switch.name, "0")))
    .output()
    .expect("the child test runs");
  let told: String = format!(
    "{}{}",
    String::from_utf8_lossy(&output.stdout),
    String::from_utf8_lossy(&output.stderr)
  );

  assert!(
    output.status.success() && told.contains("1 passed"),
    "{}: {told}",
    output.status
  );
}
