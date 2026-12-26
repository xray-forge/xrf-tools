#![expect(
  unsafe_code,
  reason = "reads the driver's memory budget through wgpu-hal's raw adapters"
)]

/// Dedicated GPU memory as reported by the driver: its total, the budget the system gives this process, and the
/// process's usage, including DLSS and the driver.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct GpuMemoryBudget {
  pub total: u64,
  pub budget: u64,
  pub used: u64,
}

impl GpuMemoryBudget {
  /// Reads the adapter's memory from its driver, or `None` where the driver reports nothing.
  ///
  /// The source is DXGI on D3D12, `VK_EXT_memory_budget` over the device-local heaps on Vulkan, and the device's
  /// working set on Metal.
  pub(crate) fn read(adapter: &wgpu::Adapter) -> Option<Self> {
    match adapter.get_info().backend {
      #[cfg(windows)]
      wgpu::Backend::Dx12 => Self::read_dx12(adapter),
      // wgpu supports Vulkan on Apple platforms only through MoltenVK's portability layer, which the workspace leaves
      // off.
      #[cfg(not(target_vendor = "apple"))]
      wgpu::Backend::Vulkan => Self::read_vulkan(adapter),
      #[cfg(target_vendor = "apple")]
      wgpu::Backend::Metal => Self::read_metal(adapter),
      _ => None,
    }
  }

  #[cfg(windows)]
  fn read_dx12(adapter: &wgpu::Adapter) -> Option<Self> {
    use windows::Win32::Graphics::Dxgi::{DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO};

    // SAFETY: the raw adapter is only queried here, never retained or changed, so wgpu's own state is untouched.
    let hal = unsafe { adapter.as_hal::<wgpu::hal::api::Dx12>() }?;
    let raw = &**hal.raw_adapter();
    let mut info: DXGI_QUERY_VIDEO_MEMORY_INFO = DXGI_QUERY_VIDEO_MEMORY_INFO::default();

    // SAFETY: node 0 is every adapter's first, and `info` is a live, writable struct of the type DXGI fills.
    unsafe { raw.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &raw mut info) }.ok()?;

    // SAFETY: a read of the live adapter's description, which DXGI returns by value.
    let description = unsafe { raw.GetDesc1() }.ok()?;

    Some(Self {
      total: description.DedicatedVideoMemory as u64,
      budget: info.Budget,
      used: info.CurrentUsage,
    })
  }

  #[cfg(not(target_vendor = "apple"))]
  fn read_vulkan(adapter: &wgpu::Adapter) -> Option<Self> {
    use ash::vk;

    // SAFETY: the raw adapter is only queried here, never retained or changed, so wgpu's own state is untouched.
    let hal = unsafe { adapter.as_hal::<wgpu::hal::api::Vulkan>() }?;

    if !hal
      .physical_device_capabilities()
      .supports_extension(ash::ext::memory_budget::NAME)
    {
      return None;
    }

    let instance: &ash::Instance = hal.shared_instance().raw_instance();
    let mut budgets: vk::PhysicalDeviceMemoryBudgetPropertiesEXT<'_> =
      vk::PhysicalDeviceMemoryBudgetPropertiesEXT::default();
    let mut properties: vk::PhysicalDeviceMemoryProperties2<'_> =
      vk::PhysicalDeviceMemoryProperties2::default().push_next(&mut budgets);

    // SAFETY: the physical device is the live instance's, and the budget struct chained into `properties` is only
    // written because the device supports `VK_EXT_memory_budget`, checked above.
    unsafe { instance.get_physical_device_memory_properties2(hal.raw_physical_device(), &mut properties) };

    let memory: vk::PhysicalDeviceMemoryProperties = properties.memory_properties;
    let heaps = memory.memory_heaps_as_slice();
    let mut total: Self = Self::default();

    for (index, heap) in heaps.iter().enumerate() {
      if heap.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL) {
        total.total += heap.size;
        total.budget += budgets.heap_budget[index];
        total.used += budgets.heap_usage[index];
      }
    }

    Some(total)
  }

  /// Metal shares memory with the CPU, so the device's recommended working set is both the total and the budget.
  #[cfg(target_vendor = "apple")]
  fn read_metal(adapter: &wgpu::Adapter) -> Option<Self> {
    use objc2_metal::MTLDevice;

    // SAFETY: the raw adapter is only queried here, never retained or changed, so wgpu's own state is untouched.
    let hal = unsafe { adapter.as_hal::<wgpu::hal::api::Metal>() }?;
    let device = hal.raw_device();
    let working_set: u64 = device.recommendedMaxWorkingSetSize();

    Some(Self {
      total: working_set,
      budget: working_set,
      used: device.currentAllocatedSize() as u64,
    })
  }
}
