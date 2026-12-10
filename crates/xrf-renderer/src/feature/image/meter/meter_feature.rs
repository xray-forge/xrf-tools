use xrf_renderer_contract::{RenderMeterReading, RenderViewOptions};
use xrf_renderer_core::{GraphBuffer, GraphBufferAccess, GraphDeclaration, StorageValue, StorageValueMut};

use crate::feature::image::meter::meter_parameters::MeterParameters;
use crate::feature::image::meter::meter_sample::MeterSample;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_frame_end::ViewFrameEnd;
use crate::frame::readback::value_readback::ValueReadback;

/// A view's spot meter, while it meters a lit view: the sample its pass writes, the readback the sample is copied into
/// without waiting, and the last reading that came back.
#[derive(Default)]
pub(crate) struct MeterFeature {
  sample: Option<(wgpu::Buffer, ValueReadback<MeterSample>)>,
  reading: Option<RenderMeterReading>,
}

impl MeterFeature {
  /// Makes its sample and readback while the view meters a lit scene; lets them and the last reading go otherwise.
  pub(crate) fn prepare(&mut self, device: &wgpu::Device, options: &RenderViewOptions) {
    if !(options.mode.is_metered && options.mode.is_lit) {
      self.release();

      return;
    }

    if self.sample.is_none() {
      self.sample = Some((
        device.create_buffer(&wgpu::BufferDescriptor {
          label: Some("meter sample"),
          size: size_of::<MeterSample>() as u64,
          usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
          mapped_at_creation: false,
        }),
        ValueReadback::new(device, "meter readback"),
      ));
    }
  }

  /// Meters the scene finished so far at the view's centre and copies the sample out, unless an earlier copy is still on
  /// its way; nothing while it does not meter.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes,
      view,
      handles: targets,
      lit,
      ..
    }: ViewRecord<'a>,
  ) {
    let Some((buffer, readback)) = &self.sample else {
      return;
    };
    let sample: GraphBuffer = bindings.import_buffer(&mut *graph, "meter sample", buffer);
    let parameters: MeterParameters = MeterParameters {
      scene: targets.scene,
      albedo_target: targets.albedo,
      light_target: targets.light,
      depth_target: targets.depth,
      lighting: lit.lighting,
      exposure: StorageValue::new(lit.exposure),
      sample: StorageValueMut::new(sample),
    };

    graph
      .add_compute_pass("meter")
      .parameters(&parameters)
      .record(move |context| passes.image.meter.record(context, view, &parameters));
    graph
      .add_encoder_pass("meter readback")
      .buffer(sample, GraphBufferAccess::CopySource)
      .keep()
      .record(move |context| {
        let source: &wgpu::Buffer = context.get_buffer(sample);

        readback.record(context.get_encoder(), source, 0);
      });
  }

  /// The latest reading, refreshed once a sample is back; none while it does not meter or before its first.
  pub(crate) fn take_reading(&mut self) -> Option<RenderMeterReading> {
    let (_, readback) = self.sample.as_ref()?;

    if let Some(Ok(sample)) = readback.take() {
      self.reading = Some(sample.to_reading());
    }

    self.reading
  }

  /// Lets go of everything it holds, made again once it is asked for.
  fn release(&mut self) {
    self.sample = None;
    self.reading = None;
  }
}

impl ViewFeature for MeterFeature {
  /// Asks for the sample this frame copied out.
  fn end_frame(&mut self, _end: &mut ViewFrameEnd<'_>) {
    if let Some((_, readback)) = &self.sample {
      readback.request();
    }
  }

  /// Drops the sample the frame copied out.
  fn abandon_frame(&mut self) {
    if let Some((_, readback)) = &self.sample {
      readback.abandon();
    }
  }
}
