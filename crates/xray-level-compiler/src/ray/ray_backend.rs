use serde::{Deserialize, Serialize};

/// Backend that traces the compile's rays through the ray model.
///
/// The CPU is the reference matched against the SDK's runs. The GPU uses hardware ray queries and is several times
/// faster, with each detail slot and cover within one step of the CPU's.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RayBackend {
  Cpu,
  /// GPU only; refused when no GPU traces rays.
  Gpu,
  /// GPU when it starts and takes the ray scene, or else the CPU.
  #[default]
  Auto,
}

impl RayBackend {
  /// Every backend, in command line order.
  pub const ALL: [Self; 3] = [Self::Cpu, Self::Gpu, Self::Auto];

  /// Returns the command line name: `cpu`, `gpu` or `auto`.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Cpu => "cpu",
      Self::Gpu => "gpu",
      Self::Auto => "auto",
    }
  }

  /// Returns the backend with the given [`Self::get_name`], or `None` for an unknown name.
  pub fn from_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|backend| backend.get_name() == name)
  }
}
