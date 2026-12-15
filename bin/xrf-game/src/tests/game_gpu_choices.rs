use std::time::Instant;

use xrf_game_devtools::DevtoolsSettingChoice;
use xrf_renderer_contract::{RenderBackend, RenderBackendAvailability, RenderGpuDescription};
use xrf_renderer_core::RenderGpu;

use crate::tools::devtools::game_gpu_choices::GameGpuChoices;

/// Returns the GPU `vendor`:`device` named `name`.
fn describe(vendor: u32, device: u32, name: &str) -> RenderGpuDescription {
  RenderGpuDescription {
    gpu: RenderGpu { vendor, device },
    name: String::from(name),
    driver: None,
  }
}

#[test]
fn labels_each_gpu_listed_by_its_name_and_its_word_so_two_of_one_name_stay_apart() {
  let choices: Vec<DevtoolsSettingChoice> = GameGpuChoices::create_choices(RenderBackendAvailability {
    backend: RenderBackend::Vulkan,
    gpus: vec![
      describe(0x10de, 0x2684, "NVIDIA GeForce RTX 4090"),
      describe(0x10de, 0x2685, "NVIDIA GeForce RTX 4090"),
    ],
    reason: None,
    is_forced: false,
  });

  assert_eq!(
    choices,
    [
      DevtoolsSettingChoice {
        word: String::from("10de:2684"),
        label: String::from("NVIDIA GeForce RTX 4090 (10de:2684)"),
      },
      DevtoolsSettingChoice {
        word: String::from("10de:2685"),
        label: String::from("NVIDIA GeForce RTX 4090 (10de:2685)"),
      },
    ]
  );
}

#[test]
fn lists_none_where_the_backend_cannot_draw() {
  let choices: Vec<DevtoolsSettingChoice> = GameGpuChoices::create_choices(RenderBackendAvailability {
    backend: RenderBackend::Vulkan,
    gpus: Vec::new(),
    reason: Some(String::from("No Vulkan adapter")),
    is_forced: false,
  });

  assert!(choices.is_empty());
}

#[test]
fn asks_for_no_listing_before_a_gpu_is_started_and_supplies_only_the_gpus_list() {
  let mut gpus: GameGpuChoices = GameGpuChoices::default();

  assert!(
    !gpus.follow(None, Instant::now()),
    "nothing listed without a GPU started"
  );
  assert!(gpus.list(RenderGpu::LIST).is_empty());
  assert!(gpus.list("keys").is_empty(), "no list but the GPUs");
}
