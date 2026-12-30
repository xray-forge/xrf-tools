use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_material::XraySurfaceDescriptor;
use xrf_renderer_contract::RenderSector;
use xrf_renderer_core::{FrameEncoder, ProxyHandle};

use crate::scene::static_scene::geometry::static_spans::StaticSpans;
use crate::scene::static_scene::item::sector::static_placed_sector::StaticPlacedSector;
use crate::scene::static_scene::item::sector::static_sector_proxy::StaticSectorProxy;
use crate::scene::static_scene::item::sector::static_sector_records::StaticSectorRecords;
use crate::scene::static_scene::item::sector::static_staged_records::StaticStagedRecords;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::texture::streaming::texture_streaming_scene::TextureStreamingScene;
use crate::scene::texture::streaming::texture_streaming_view::TextureStreamingView;

impl StaticScene {
  /// Allocates a sector's ranges, so a loader thread can write its records (`StaticPlacedSector::stage`) before
  /// `add_sector` adds it. Nothing draws it until then, since free ranges read as empty.
  ///
  /// # Errors
  ///
  /// Returns an error when a buffer would outgrow the device's limit; the sector then holds no ranges, but its surfaces
  /// and texture slots stay.
  pub(crate) fn place_sector(
    &mut self,
    context: &mut StaticItemContext<'_>,
    descriptors: &[XraySurfaceDescriptor],
    records: StaticSectorRecords,
  ) -> XrfResult<StaticPlacedSector> {
    let surface_rows: Vec<u32> = {
      xrf_profiler::scope!("put surfaces");

      let rows: Vec<u32> = self.surfaces.resolve_sector(&records.surfaces, descriptors, context);

      self.surfaces.put(context.device, context.encoder);

      rows
    };

    self.cull.check_capacities(context.device, &records.writer.capacities)?;

    let spans: StaticSpans = self
      .geometry
      .allocate(context.device, context.encoder, &records.writer)?;

    self.cull.add_capacities(&records.writer.capacities);

    Ok(StaticPlacedSector {
      records,
      spans,
      surface_rows,
    })
  }

  /// Adds a placed sector at the handle the world allocated, its geometry and its `staged` records copied on the GPU
  /// from their staging buffers.
  ///
  /// # Errors
  ///
  /// Returns an error when the handle is taken, or the one that stopped the staging; the sector's ranges are then freed.
  pub(crate) fn add_sector(
    &mut self,
    encoder: &FrameEncoder,
    handle: ProxyHandle<RenderSector>,
    placed: StaticPlacedSector,
    staged: XrfResult<StaticStagedRecords>,
  ) -> XrfResult {
    let StaticPlacedSector {
      records:
        StaticSectorRecords {
          sector,
          writer,
          swaying,
          streaming_bounds,
          bounds,
          sphere,
          ..
        },
      spans,
      ..
    } = placed;

    let staged: XrfResult<StaticStagedRecords> = if self.sectors.is_held(handle) {
      Err(XrfError::invalid(format!(
        "Sector posted at {handle:?}, which holds one already"
      )))
    } else {
      staged
    };

    match staged {
      Ok(staged) => {
        xrf_profiler::scope!("copy geometry");

        self.geometry.copy(&spans, &writer, &staged);

        // The encoder is submitted after the scene flushes these copies.
        for page in staged.pages {
          page.recall(encoder);
        }
      }
      Err(error) => {
        self.geometry.release(spans);
        self.cull.remove_capacities(&writer.capacities);

        return Err(error);
      }
    }

    for row in &writer.rows {
      self.geometry.add_row(*row);
    }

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
        streaming_bounds: streaming_bounds.into(),
      },
    );

    Ok(())
  }

  /// Returns how many sectors were added; none is ever removed.
  pub(crate) fn count_sectors(&self) -> usize {
    self.sectors.as_slice().len()
  }

  /// Returns the sectors as the streamer measures them for `views`.
  pub(crate) fn get_streaming_scene(&self, views: Vec<TextureStreamingView>) -> TextureStreamingScene {
    TextureStreamingScene {
      sectors: self
        .sectors
        .as_slice()
        .iter()
        .map(|sector| Arc::clone(&sector.streaming_bounds))
        .collect(),
      surfaces: Arc::clone(self.surfaces.get_streaming_surfaces()),
      views,
    }
  }

  pub(super) fn find_sector(&self, sector: u32) -> Option<&StaticSectorProxy> {
    self.sectors.as_slice().iter().find(|it| it.sector == sector)
  }
}
