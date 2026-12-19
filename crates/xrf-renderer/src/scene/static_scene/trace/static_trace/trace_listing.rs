use xrf_collections::HashMap;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderModel, StaticLayout};
use xrf_renderer_core::ProxyHandle;

use crate::scene::static_scene::trace::static_trace::StaticTrace;
use crate::scene::static_scene::trace::static_trace::trace_inputs::TraceInputs;
use crate::scene::static_scene::trace::static_trace::trace_structure::TraceStructure;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;
use crate::scene::static_scene::trace::static_trace_instance::StaticTraceInstance;
use crate::scene::static_scene::trace::static_trace_record::StaticTraceRecord;
use crate::scene::static_scene::trace::static_trace_swaying::StaticTraceSwaying;

/// Build listing: instance table, records, top-level instances with structures and transforms, tree instances, and
/// movable object entries.
pub(super) struct TraceListing {
  pub(super) table: Vec<StaticTraceInstance>,
  pub(super) records: Vec<StaticTraceRecord>,
  pub(super) instances: Vec<(TraceStructure, [f32; 12])>,
  pub(super) swaying: Vec<StaticTraceSwaying>,
  pub(super) movable_instances: HashMap<u32, u32>,
}

impl TraceListing {
  /// Lists the instance table, records and top-level instances of `inputs` in one order, so an instance's custom index
  /// is its table position, leaving out what stands on a structure `is_built` says is not built yet. Model records are
  /// listed once and shared; tree instances and trailing movable entries, which no top-level instance names, are listed
  /// too.
  pub(super) fn list(inputs: &TraceInputs<'_>, is_built: impl Fn(TraceStructure) -> bool) -> Self {
    let TraceInputs {
      sectors,
      models,
      objects,
      movable,
      ..
    } = inputs;
    let mut table: Vec<StaticTraceInstance> = Vec::new();
    let mut records: Vec<StaticTraceRecord> = Vec::new();
    let mut instances: Vec<(TraceStructure, [f32; 12])> = Vec::new();
    let mut swaying: Vec<StaticTraceSwaying> = Vec::new();

    for (sector, sections, groups) in sectors {
      if !sections.is_empty() && is_built(TraceStructure::Baked(*sector)) {
        table.push(StaticTraceInstance::new(
          records.len() as u32,
          StaticTrace::ORIGIN_PLACE,
          &StaticTrace::IDENTITY,
        ));
        instances.push((TraceStructure::Baked(*sector), StaticTrace::IDENTITY));
        records.extend(sections.iter().map(StaticTraceRecord::from));
      }

      for (index, group) in groups.iter().enumerate() {
        if !is_built(TraceStructure::Group(*sector, index)) {
          continue;
        }

        let first_record: u32 = records.len() as u32;

        records.push(StaticTraceRecord::from(&group.geometry));

        for (offset, transform) in group.transforms.iter().enumerate() {
          let place: u32 = group.first_place + offset as u32;

          if group.geometry.layout == StaticLayout::Tree {
            swaying.push(StaticTraceSwaying {
              index: instances.len() as u32,
              place,
              position: Vec3::new(transform[3], transform[7], transform[11]),
              transform: *transform,
              geometry: group.geometry,
            });
          }

          table.push(StaticTraceInstance::new(first_record, place, transform));
          instances.push((TraceStructure::Group(*sector, index), *transform));
        }
      }
    }

    let mut first_records: HashMap<ProxyHandle<RenderModel>, u32> = HashMap::with_capacity(models.len());

    for (model, geometries) in models
      .iter()
      .filter(|(model, _)| is_built(TraceStructure::Model(*model)))
    {
      first_records.insert(*model, records.len() as u32);
      records.extend(geometries.iter().map(StaticTraceRecord::from));
    }

    for (model, place, transform) in objects.iter().filter(|(model, ..)| first_records.contains_key(model)) {
      let transform: [f32; 12] = StaticTraceGroup::pack_transform(transform);

      table.push(StaticTraceInstance::new(first_records[model], *place, &transform));
      instances.push((TraceStructure::Model(*model), transform));
    }

    // A movable object's entry is read by the instance a view stands for it, its transform's scale its own however its
    // transform is updated.
    let mut listed: HashMap<u32, u32> = HashMap::with_capacity(movable.len());

    for (model, place, transform) in movable.iter().filter(|(model, ..)| first_records.contains_key(model)) {
      listed.insert(*place, table.len() as u32);
      table.push(StaticTraceInstance::new(
        first_records[model],
        *place,
        &StaticTraceGroup::pack_transform(transform),
      ));
    }

    Self {
      table,
      records,
      instances,
      swaying,
      movable_instances: listed,
    }
  }
}
