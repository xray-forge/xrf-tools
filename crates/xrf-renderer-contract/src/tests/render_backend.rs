use xrf_env_flags::EnvFlags;

use crate::settings::gpu::render_backend::RenderBackend;

#[cfg(not(target_vendor = "apple"))]
#[test]
fn tries_the_asked_backend_first_then_the_rest() {
  assert_eq!(RenderBackend::list_tried(None), RenderBackend::ALL.to_vec());
  assert_eq!(
    RenderBackend::list_tried(Some(RenderBackend::Vulkan)),
    vec![RenderBackend::Vulkan, RenderBackend::D3d12]
  );
  assert_eq!(
    RenderBackend::list_tried(Some(RenderBackend::D3d12)),
    vec![RenderBackend::D3d12, RenderBackend::Vulkan]
  );
}

#[test]
fn tries_only_the_backends_this_platform_builds() {
  for asked in [RenderBackend::D3d12, RenderBackend::Vulkan, RenderBackend::Metal] {
    let tried: Vec<RenderBackend> = RenderBackend::list_tried(Some(asked));

    assert!(tried.iter().all(|it| it.is_built()), "{asked:?} tried {tried:?}");
    assert_eq!(tried.len(), RenderBackend::ALL.len());
    assert_eq!(tried[0], if asked.is_built() { asked } else { RenderBackend::ALL[0] });
  }

  assert_eq!(RenderBackend::default(), RenderBackend::ALL[0]);
}

#[cfg(target_vendor = "apple")]
#[test]
fn draws_with_metal_alone_on_apple_platforms() {
  assert_eq!(RenderBackend::ALL, &[RenderBackend::Metal]);
}

#[test]
fn names_backends_as_the_settings_do() {
  assert_eq!(serde_json::to_string(&RenderBackend::D3d12).unwrap(), "\"d3d12\"");
  assert_eq!(
    serde_json::from_str::<RenderBackend>("\"vulkan\"").unwrap(),
    RenderBackend::Vulkan
  );
}

#[test]
fn prefers_the_asked_backend_else_the_first() {
  let last: RenderBackend = *RenderBackend::ALL.last().expect("every platform builds a backend");

  assert_eq!(RenderBackend::get_preferred(None), RenderBackend::ALL[0]);
  assert_eq!(RenderBackend::get_preferred(Some(last)), last);

  if EnvFlags::RENDER_BACKEND.get_raw().is_none() {
    assert_eq!(
      RenderBackend::get_asked(Some(RenderBackend::Vulkan)),
      Some(RenderBackend::Vulkan)
    );
    assert_eq!(RenderBackend::get_asked(None), None);
  }
}
