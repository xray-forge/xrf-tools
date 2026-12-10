use crate::camera::camera_view::CameraView;
use crate::contract::feature::lighting::lights::render_light_shadow_filter::RenderLightShadowFilter;
use crate::contract::feature::lighting::lights::render_lights_settings::RenderLightsSettings;
use crate::contract::report::applied::render_applied_report::RenderAppliedReport;
use crate::contract::report::frame::render_pool_use::RenderPoolUse;
use crate::contract::report::scene::render_lights_report::RenderLightsReport;
use crate::feature::lighting::lights::lights_pass::LightsPass;
use crate::feature::lighting::lights::lights_uniform::LightsUniform;
use crate::feature::lighting::lights::records::light_record::LightRecord;
use crate::feature::lighting::lights::records::volumetric_light_record::VolumetricLightRecord;
use crate::feature::lighting::lights::records::volumetric_lights_uniform::VolumetricLightsUniform;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::readback::stats_readback::StatsReadback;

mod lights_feature_passes;
mod lights_feature_records;

/// Clusters the view is cut into, and lights one holds at most.
const LIGHT_CLUSTERS: u64 = LightsPass::LIGHT_CLUSTERS as u64;
const LIGHT_CLUSTER_CAPACITY: u64 = LightsPass::LIGHT_CLUSTER_CAPACITY as u64;

/// The bytes after the clusters' counts the binning counts its overflow in, as a readback copies them.
const OVERFLOW_BYTES: u64 = 16;

/// A level's local lights as one view lights its frame with them: the nearest in its camera, written out
/// in its view space, the clusters the lights pass bins them into, and what they came to.
pub(crate) struct LightsFeature {
  /// The lights as the view asks for them this frame.
  settings: RenderLightsSettings,
  /// The records written this frame, nearest first, `MAX_LIGHTS` at most.
  records: Vec<LightRecord>,
  pub record_buffer: wgpu::Buffer,
  /// The shafts the shadowed lights draw this frame, the slices each draws beside it, and what they all share.
  volumes: Vec<VolumetricLightRecord>,
  volume_slices: Vec<u32>,
  pub volume_buffer: wgpu::Buffer,
  volumes_uniform: VolumetricLightsUniform,
  pub counts: wgpu::Buffer,
  pub items: wgpu::Buffer,
  /// What the passes bin and light the records with this frame.
  pub uniform: LightsUniform,
  count: u32,
  /// What the last frame's lights came to, and the binning's count of the clusters it filled, read back.
  report: RenderLightsReport,
  overflow: StatsReadback,
  /// What a zone's range strays by each frame.
  random: u64,
}

impl LightsFeature {
  /// Lights standing in view at most in one frame: the nearest are kept.
  pub(crate) const MAX_LIGHTS: usize = 1024;

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    let storage = |label: &str, size: u64| -> wgpu::Buffer {
      device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
      })
    };

    Self {
      settings: RenderLightsSettings::default(),
      records: Vec::with_capacity(Self::MAX_LIGHTS),
      record_buffer: storage("light records", (Self::MAX_LIGHTS * size_of::<LightRecord>()) as u64),
      volumes: Vec::with_capacity(Self::MAX_LIGHTS),
      volume_slices: Vec::with_capacity(Self::MAX_LIGHTS),
      volume_buffer: storage(
        "volumetric lights",
        (Self::MAX_LIGHTS * size_of::<VolumetricLightRecord>()) as u64,
      ),
      volumes_uniform: VolumetricLightsUniform::default(),
      // The clusters' counts, then the binning's two words of overflow.
      counts: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("light cluster counts"),
        size: LIGHT_CLUSTERS * 4 + OVERFLOW_BYTES,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
      }),
      items: storage("light cluster items", LIGHT_CLUSTERS * LIGHT_CLUSTER_CAPACITY * 4),
      uniform: LightsUniform::default(),
      count: 0,
      report: RenderLightsReport::default(),
      overflow: StatsReadback::new(device),
      random: 0x9E37_79B9_7F4A_7C15,
    }
  }

  /// Starts this frame's lights as the view asks for them (`settings`), their shafts sharing `volumes`: none written.
  pub(crate) fn begin(&mut self, settings: RenderLightsSettings, volumes: VolumetricLightsUniform) {
    self.settings = settings;
    self.records.clear();
    self.volumes.clear();
    self.volume_slices.clear();
    self.report = RenderLightsReport::default();
    self.volumes_uniform = volumes;
  }

  /// Counts the lights in view past those the records hold.
  pub(crate) fn set_excess(&mut self, excess: u32) {
    self.report.excess = excess;
  }

  /// Writes a light's record after those written before; answers its index, none once `MAX_LIGHTS` are written.
  pub(crate) fn push(&mut self, record: LightRecord) -> Option<u32> {
    if self.records.len() >= Self::MAX_LIGHTS {
      return None;
    }

    self.records.push(record);

    Some(self.records.len() as u32 - 1)
  }

  /// The same, the light counted shadowed.
  pub(crate) fn push_shadowed(&mut self, record: LightRecord) -> Option<u32> {
    let index: Option<u32> = self.push(record);

    self.report.shadowed += u32::from(index.is_some());

    index
  }

  /// Adds the shafts a written record draws, and the slices they draw.
  pub(crate) fn push_volume(&mut self, volume: VolumetricLightRecord, slices: u32) {
    self.volumes.push(volume);
    self.volume_slices.push(slices);
  }

  /// The next of the view's random numbers a zone's range strays by: xorshift64, which needs nothing seeded but a
  /// state that is never zero.
  pub(crate) fn next_random(&mut self) -> u64 {
    self.random ^= self.random << 13;
    self.random ^= self.random >> 7;
    self.random ^= self.random << 17;

    self.random
  }

  /// Writes into `applied` the lights as the view asks for them this frame, none while they are off.
  pub(crate) fn describe(&self, applied: &mut RenderAppliedReport) {
    applied.lights = Some(self.settings).filter(|settings| settings.is_enabled);
  }

  /// Whether a shadowed light draws shafts this frame.
  pub(crate) fn has_volumes(&self) -> bool {
    !self.volumes.is_empty()
  }

  /// The slices each of this frame's shafts draws, in their order.
  pub(crate) fn get_volume_slices(&self) -> &[u32] {
    &self.volume_slices
  }

  /// What this frame's shafts share.
  pub(crate) fn get_volumes_uniform(&self) -> &VolumetricLightsUniform {
    &self.volumes_uniform
  }

  /// Writes the records written this frame and what the passes bin and light them with, and notes the share of the
  /// scene's shadow atlas in use (`atlas`).
  pub(crate) fn write(
    &mut self,
    encoder: &mut FrameEncoder,
    camera: &CameraView,
    filter: RenderLightShadowFilter,
    atlas: RenderPoolUse,
  ) {
    self.report.atlas = atlas;
    self.count = self.records.len() as u32;
    self.report.in_view = self.count;
    self.uniform = LightsUniform::new(self.count, camera, filter);

    if !self.records.is_empty() {
      encoder.write_buffer(&self.record_buffer, 0, bytemuck::cast_slice(&self.records));
    }

    self.report.volumetric = self.volumes.len() as u32;

    if !self.volumes.is_empty() {
      encoder.write_buffer(&self.volume_buffer, 0, bytemuck::cast_slice(&self.volumes));
    }
  }

  /// Clears the binning's overflow words before it counts this frame's.
  pub(crate) fn clear_overflow(&self, encoder: &mut wgpu::CommandEncoder) {
    encoder.clear_buffer(&self.counts, LIGHT_CLUSTERS * 4, Some(OVERFLOW_BYTES));
  }

  /// Copies the binning's overflow out with this frame's work, for a report a frame or more later.
  pub(crate) fn record_overflow(&self, encoder: &mut wgpu::CommandEncoder) {
    self.overflow.record(encoder, &self.counts, LIGHT_CLUSTERS * 4);
  }

  /// Asks for the overflow recorded with the frame just submitted.
  pub(crate) fn request_report(&self) {
    self.overflow.request();
  }

  /// Drops the overflow recorded with a frame that was never submitted.
  pub(crate) fn abandon_report(&self) {
    self.overflow.abandon();
  }

  /// What the last frame's lights came to, with the binning's overflow as last read back.
  pub(crate) fn take_report(&mut self) -> RenderLightsReport {
    let [full_clusters, dropped, ..] = self.overflow.take();

    RenderLightsReport {
      full_clusters,
      dropped,
      ..self.report
    }
  }
}

impl ViewFeature for LightsFeature {
  fn release(&mut self) {
    self.records.clear();
    self.volumes.clear();
    self.volume_slices.clear();
    self.count = 0;
  }
}
