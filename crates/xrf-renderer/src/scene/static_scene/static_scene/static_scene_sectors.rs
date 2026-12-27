use xrf_error::{XrfError, XrfResult};
use xrf_material::XraySurfaceDescriptor;
use xrf_renderer_contract::RenderSector;
use xrf_renderer_core::ProxyHandle;

use crate::scene::static_scene::geometry::static_spans::StaticSpans;
use crate::scene::static_scene::item::sector::static_sector_proxy::StaticSectorProxy;
use crate::scene::static_scene::item::sector::static_sector_records::StaticSectorRecords;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::static_scene::StaticScene;

impl StaticScene {
  /// Adds a sector's records at the handle the world allocated, with its geometry copied on the GPU from its staging
  /// buffer.
  ///
  /// # Errors
  ///
  /// Returns an error when the handle is taken or a buffer would outgrow the device's limit; the sector is then not
  /// added, but its surfaces and texture slots stay.
  pub(crate) fn add_sector(
    &mut self,
    context: &mut StaticItemContext<'_>,
    descriptors: &[XraySurfaceDescriptor],
    handle: ProxyHandle<RenderSector>,
    records: StaticSectorRecords,
  ) -> XrfResult {
    if self.sectors.is_held(handle) {
      return Err(XrfError::invalid(format!(
        "Sector posted at {handle:?}, which holds one already"
      )));
    }

    let StaticSectorRecords {
      sector,
      mut writer,
      surfaces,
      swaying,
      bounds,
      sphere,
    } = records;

    {
      xrf_profiler::scope!("put surfaces");

      let rows: Vec<u32> = self
        .surfaces
        .resolve_sector(&mut writer, &surfaces, descriptors, context);

      writer.relocate_surfaces(&rows);
      self
        .surfaces
        .put(context.device, context.queue, context.encoder, &writer);
    }

    self.cull.check_capacities(context.device, &writer.capacities)?;

    let spans: StaticSpans = {
      xrf_profiler::scope!("write geometry");

      let spans: StaticSpans = self.geometry.allocate(context.device, context.queue, &writer)?;

      writer.relocate(&spans);
      self.geometry.write(&spans, &writer);

      for row in &writer.rows {
        self.geometry.add_row(*row);
      }

      spans
    };

    self.cull.add_capacities(&writer.capacities);
    self.sway_reach = swaying.iter().map(|place| place.reach).fold(self.sway_reach, f32::max);
    self.swaying.extend(swaying);
    self.note_change(sphere, true);

    self.sectors.insert(
      handle,
      StaticSectorProxy {
        bounds,
        sector,
        spans,
        slot_infos: writer.slot_infos,
        cluster_slots: writer.cluster_slots,
        impostor_shaders: writer.impostor_shaders,
        trace_geometries: writer.trace_geometries,
        trace_groups: writer.trace_groups,
        sorted_runs: writer.sorted_runs,
        sights: writer.sights,
      },
    );

    Ok(())
  }

  pub(super) fn find_sector(&self, sector: u32) -> Option<&StaticSectorProxy> {
    self.sectors.as_slice().iter().find(|it| it.sector == sector)
  }
}
