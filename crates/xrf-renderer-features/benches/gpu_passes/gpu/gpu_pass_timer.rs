use std::cell::Cell;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use xrf_renderer_core::{GpuInstanceFlags, GpuInstances};
use xrf_testing::TestSkip;

use crate::gpu::raster_target::RasterTarget;

/// Times passes on one GPU by its own timestamps at their beginning and end, so neither recording nor waiting counts.
pub(crate) struct GpuPassTimer {
  pub device: wgpu::Device,
  pub queue: wgpu::Queue,
  /// Backend, whose name separates a machine's backends in the report.
  pub backend: wgpu::Backend,
  stamps: wgpu::QuerySet,
  resolved: wgpu::Buffer,
  read: wgpu::Buffer,
  /// Latest timestamp read. Every one of a later batch must follow it.
  latest: Cell<u64>,
}

impl GpuPassTimer {
  /// Backends to time, where the machine has hardware for them.
  const BACKENDS: [wgpu::Backends; 3] = [wgpu::Backends::DX12, wgpu::Backends::VULKAN, wgpu::Backends::METAL];
  /// Passes recorded in one submission, which keeps the GPU busy between them.
  const BATCH: u32 = 16;
  const BYTES: u64 = Self::BATCH as u64 * 2 * wgpu::QUERY_SIZE as u64;

  /// Features the static scene's draws read their textures with, if the adapter has them.
  pub(crate) const TEXTURE_ARRAYS: wgpu::Features = wgpu::Features::TEXTURE_BINDING_ARRAY
    .union(wgpu::Features::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING);

  /// Feature that lets a 32-bit float texture be bound as filterable, if the adapter has it.
  pub(crate) const WHOLE_FLOATS: wgpu::Features = wgpu::Features::FLOAT32_FILTERABLE;

  /// Creates a timer on every backend the machine has hardware for. Backends without timestamps are skipped with a
  /// message.
  pub(crate) fn list() -> Vec<Self> {
    Self::BACKENDS.into_iter().filter_map(Self::open).collect()
  }

  fn open(backends: wgpu::Backends) -> Option<Self> {
    let mut descriptor: wgpu::InstanceDescriptor = wgpu::InstanceDescriptor::new_without_display_handle();

    descriptor.backends = backends;
    descriptor.flags = GpuInstanceFlags::DEFAULT;

    let instance: wgpu::Instance = GpuInstances::create(|| wgpu::Instance::new(descriptor));
    let adapter: wgpu::Adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
      power_preference: wgpu::PowerPreference::HighPerformance,
      ..Default::default()
    }))
    .ok()?;
    let info: wgpu::AdapterInfo = adapter.get_info();

    if info.device_type == wgpu::DeviceType::Cpu {
      return None;
    }

    if !adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
      TestSkip::report(format_args!("{} writes no timestamps on {:?}", info.name, info.backend));

      return None;
    }

    let (device, queue): (wgpu::Device, wgpu::Queue) =
      pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("gpu pass bench"),
        required_features: wgpu::Features::TIMESTAMP_QUERY
          | (adapter.features() & (Self::TEXTURE_ARRAYS | Self::WHOLE_FLOATS)),
        required_limits: adapter.limits(),
        ..Default::default()
      }))
      .expect("a device with the adapter's own limits");

    eprintln!(
      "Timing on {} ({:?}, driver {})",
      info.name, info.backend, info.driver_info
    );

    let buffer = |label: &str, usage: wgpu::BufferUsages| -> wgpu::Buffer {
      device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: Self::BYTES,
        usage,
        mapped_at_creation: false,
      })
    };

    Some(Self {
      stamps: device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some("pass stamps"),
        ty: wgpu::QueryType::Timestamp,
        count: Self::BATCH * 2,
      }),
      resolved: buffer(
        "resolved stamps",
        wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
      ),
      read: buffer(
        "read stamps",
        wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
      ),
      backend: info.backend,
      latest: Cell::new(0),
      device,
      queue,
    })
  }

  /// Returns the total GPU time of `count` passes recorded by `record`.
  ///
  /// # Panics
  ///
  /// Panics when a pass has no timestamp at an end, keeps one of an earlier batch, or ends before it begins.
  pub(crate) fn time(&self, count: u64, record: &dyn Fn(&mut wgpu::ComputePass<'_>)) -> Duration {
    self.sum_batches(count, |batch| self.time_batch(batch, record))
  }

  /// Returns the total GPU time of `count` passes that `record` draws into `target`, measured over whole batches: a GPU
  /// starts a pass's vertices while the last one's texels are still drawn.
  ///
  /// # Panics
  ///
  /// Panics in the same cases as `time`.
  pub(crate) fn time_draws(
    &self,
    count: u64,
    target: &RasterTarget,
    record: &dyn Fn(&mut wgpu::RenderPass<'_>),
  ) -> Duration {
    self.sum_batches(count, |batch| {
      let mut encoder: wgpu::CommandEncoder = self.device.create_command_encoder(&Default::default());

      for index in 0..batch {
        let is_end: bool = index == 0 || index == batch - 1;

        record(&mut target.begin(
          &mut encoder,
          is_end.then_some(wgpu::RenderPassTimestampWrites {
            query_set: &self.stamps,
            beginning_of_pass_write_index: (index == 0).then_some(0),
            end_of_pass_write_index: (index == batch - 1).then_some(1),
          }),
        ));
      }

      self.queue.submit([encoder.finish()]);
      self.read_stamps(1)
    })
  }

  /// Returns the total time of `count` passes, given the ticks `time_batch` returns for a batch.
  fn sum_batches(&self, count: u64, time_batch: impl Fn(u32) -> u64) -> Duration {
    let mut left: u64 = count;
    let mut ticks: u64 = 0;

    while left > 0 {
      let batch: u32 = left.min(u64::from(Self::BATCH)) as u32;

      ticks += time_batch(batch);
      left -= u64::from(batch);
    }

    Duration::from_nanos((ticks as f64 * f64::from(self.queue.get_timestamp_period())) as u64)
  }

  /// Returns the total ticks of `batch` passes in one submission.
  fn time_batch(&self, batch: u32, record: &dyn Fn(&mut wgpu::ComputePass<'_>)) -> u64 {
    let mut encoder: wgpu::CommandEncoder = self.device.create_command_encoder(&Default::default());

    for index in 0..batch {
      record(&mut encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
        label: Some("timed pass"),
        timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
          query_set: &self.stamps,
          beginning_of_pass_write_index: Some(index * 2),
          end_of_pass_write_index: Some(index * 2 + 1),
        }),
      }));
    }

    self.queue.submit([encoder.finish()]);
    self.read_stamps(batch)
  }

  /// Returns the total ticks between the two timestamps of each of the first `pairs` the last passes wrote.
  fn read_stamps(&self, pairs: u32) -> u64 {
    self.wait();

    // Resolved after the passes are done. In the same submission, Metal resolves the last pass's timestamps before it
    // writes them and returns those of the batch before.
    let mut encoder: wgpu::CommandEncoder = self.device.create_command_encoder(&Default::default());

    encoder.resolve_query_set(&self.stamps, 0..pairs * 2, &self.resolved, 0);
    encoder.copy_buffer_to_buffer(&self.resolved, 0, &self.read, 0, Self::BYTES);
    self.queue.submit([encoder.finish()]);

    let before: u64 = self.latest.get();

    self
      .map::<u64>(&self.read)
      .as_chunks::<2>()
      .0
      .iter()
      .take(pairs as usize)
      .map(|[begun, ended]| {
        assert!(
          *begun > before && ended > begun,
          "a pass is stamped where it begins and, later, where it ends: {begun}, {ended}, after {before}"
        );
        self.latest.set(self.latest.get().max(*ended));

        ended - begun
      })
      .sum()
  }

  /// Returns the words of `buffer`, a storage buffer the passes wrote.
  pub(crate) fn read_words(&self, buffer: &wgpu::Buffer) -> Vec<u32> {
    let read: wgpu::Buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("read words"),
      size: buffer.size(),
      usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let mut encoder: wgpu::CommandEncoder = self.device.create_command_encoder(&Default::default());

    encoder.copy_buffer_to_buffer(buffer, 0, &read, 0, buffer.size());
    self.queue.submit([encoder.finish()]);

    self.map(&read)
  }

  /// Waits until the GPU has finished all submitted work.
  fn wait(&self) {
    self
      .device
      .poll(wgpu::PollType::wait_indefinitely())
      .expect("the GPU finishes");
  }

  /// Returns the contents of the mappable `buffer` once the GPU has finished all submitted work.
  fn map<T: bytemuck::Pod>(&self, buffer: &wgpu::Buffer) -> Vec<T> {
    let (sender, receiver) = channel();
    let receiver: Receiver<Result<(), wgpu::BufferAsyncError>> = receiver;

    buffer.map_async(wgpu::MapMode::Read, .., move |result| {
      sender.send(result).expect("the buffer is waited for");
    });
    self.wait();
    receiver.recv().expect("the map answers").expect("the buffer maps");

    let values: Vec<T> = {
      let view: wgpu::BufferView = buffer.get_mapped_range(..).expect("the buffer is mapped");

      bytemuck::pod_collect_to_vec(&view)
    };

    buffer.unmap();

    values
  }
}
