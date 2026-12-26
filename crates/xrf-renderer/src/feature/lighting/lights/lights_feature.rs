use xrf_renderer_contract::{
  CameraView, RenderAppliedReport, RenderLightShadowFilter, RenderLightsReport, RenderLightsSettings, RenderPoolUse,
};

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

/// Clusters of the view, and the most lights one holds.
const LIGHT_CLUSTERS: u64 = LightsPass::LIGHT_CLUSTERS as u64;
const LIGHT_CLUSTER_CAPACITY: u64 = LightsPass::LIGHT_CLUSTER_CAPACITY as u64;

/// Bytes of the binning's overflow words, which follow the clusters' counts, as a readback copies them.
const OVERFLOW_BYTES: u64 = 16;

/// Local lights of a level as one view lights its frame with them: their view-space records, their clusters and their
/// report.
pub(crate) struct LightsFeature {
  /// Settings the view asks for this frame.
  settings: RenderLightsSettings,
  /// Records written this frame, nearest first, at most `MAX_LIGHTS`.
  records: Vec<LightRecord>,
  pub record_buffer: wgpu::Buffer,
  /// Shafts of the shadowed lights this frame, the slices of each, and their shared uniform.
  volumes: Vec<VolumetricLightRecord>,
  volume_slices: Vec<u32>,
  pub volume_buffer: wgpu::Buffer,
  volumes_uniform: VolumetricLightsUniform,
  pub counts: wgpu::Buffer,
  pub items: wgpu::Buffer,
  /// Settings the passes bin and light this frame's records with.
  pub uniform: LightsUniform,
  count: u32,
  /// Report of the last frame's lights, and the binning's overflow count read back.
  report: RenderLightsReport,
  overflow: StatsReadback,
  /// State of the random numbers a zone's range jitters by.
  random: u64,
}

impl LightsFeature {
  /// Most lights in view in one frame; the nearest are kept.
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
      // The clusters' counts, then the binning's two overflow words.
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

  /// Starts a frame with no lights written, their shafts sharing `volumes`.
  pub(crate) fn begin(&mut self, settings: RenderLightsSettings, volumes: VolumetricLightsUniform) {
    self.settings = settings;
    self.records.clear();
    self.volumes.clear();
    self.volume_slices.clear();
    self.report = RenderLightsReport::default();
    self.volumes_uniform = volumes;
  }

  /// Records how many lights in view did not fit the records.
  pub(crate) fn set_excess(&mut self, excess: u32) {
    self.report.excess = excess;
  }

  /// Appends a light's record and returns its index, or `None` once `MAX_LIGHTS` are written.
  pub(crate) fn push(&mut self, record: LightRecord) -> Option<u32> {
    if self.records.len() >= Self::MAX_LIGHTS {
      return None;
    }

    self.records.push(record);

    Some(self.records.len() as u32 - 1)
  }

  /// Appends a light's record as [`Self::push`] does, and counts it as shadowed.
  pub(crate) fn push_shadowed(&mut self, record: LightRecord) -> Option<u32> {
    let index: Option<u32> = self.push(record);

    self.report.shadowed += u32::from(index.is_some());

    index
  }

  /// Adds a written record's shafts and the slices they draw.
  pub(crate) fn push_volume(&mut self, volume: VolumetricLightRecord, slices: u32) {
    self.volumes.push(volume);
    self.volume_slices.push(slices);
  }

  /// Returns the next random number a zone's range jitters by, from xorshift64, whose state is never zero.
  pub(crate) fn next_random(&mut self) -> u64 {
    self.random ^= self.random << 13;
    self.random ^= self.random >> 7;
    self.random ^= self.random << 17;

    self.random
  }

  /// Writes this frame's light settings into `applied`, or none while the lights are off.
  pub(crate) fn describe(&self, applied: &mut RenderAppliedReport) {
    applied.lights = Some(self.settings).filter(|settings| settings.is_enabled);
  }

  /// Returns whether a shadowed light draws shafts this frame.
  pub(crate) fn has_volumes(&self) -> bool {
    !self.volumes.is_empty()
  }

  /// Returns the slices of each of this frame's shafts, in their order.
  pub(crate) fn get_volume_slices(&self) -> &[u32] {
    &self.volume_slices
  }

  /// Returns the uniform this frame's shafts share.
  pub(crate) fn get_volumes_uniform(&self) -> &VolumetricLightsUniform {
    &self.volumes_uniform
  }

  /// Writes this frame's records and settings to the GPU, and reports the use of the scene's shadow atlas (`atlas`).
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

  /// Copies the binning's overflow out for a report a frame or more later.
  pub(crate) fn record_overflow(&self, encoder: &mut wgpu::CommandEncoder) {
    self.overflow.record(encoder, &self.counts, LIGHT_CLUSTERS * 4);
  }

  /// Returns the last frame's report, with the overflow last read back.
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
  /// Requests the readback of the overflow this frame copied out.
  fn end_frame(&mut self) {
    self.overflow.request();
  }

  /// Drops the overflow the frame copied out.
  fn abandon_frame(&mut self) {
    self.overflow.abandon();
  }
}
