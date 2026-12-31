use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::{Mat4, UVec4};
use xrf_renderer_contract::{RenderModel, StaticModel, StaticObjectHemisphere, VertexLayout};
use xrf_renderer_core::ProxyHandle;

use crate::scene::static_scene::draw::slot::static_slot::StaticSlot;
use crate::scene::static_scene::draw::slot::static_slot_draw::StaticSlotDraw;
use crate::scene::static_scene::draw::slot::static_slot_info::StaticSlotInfo;
use crate::scene::static_scene::draw::slot::static_written_slot::StaticWrittenSlot;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_sight::StaticSight;
use crate::scene::static_scene::geometry::static_cluster_run::StaticClusterRun;
use crate::scene::static_scene::geometry::static_geometry_base::StaticGeometryBase;
use crate::scene::static_scene::geometry::static_geometry_source::StaticGeometrySource;
use crate::scene::static_scene::geometry::static_spans::StaticSpans;
use crate::scene::static_scene::item::model::static_model_proxy::StaticModelProxy;
use crate::scene::static_scene::item::model::static_model_skin::StaticModelSkin;
use crate::scene::static_scene::item::model::static_model_slot::StaticModelSlot;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;
use crate::scene::static_scene::static_scene::{MODEL_ROW_CLUSTERS, StaticScene};
use crate::scene::static_scene::surface::build::static_surface_request::StaticSurfaceRequest;
use crate::scene::static_scene::surface::static_model_surface_key::StaticModelSurfaceKey;
use crate::scene::static_scene::surface::static_surface_use::StaticSurfaceUse;
use crate::scene::static_scene::trace::static_trace_density::StaticTraceDensity;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;

impl StaticScene {
  /// Adds a spawned model at the handle the world allocated: its geometry once and its slots, in which each object gets
  /// a row.
  ///
  /// # Errors
  ///
  /// Returns an error when the handle is taken or a buffer would outgrow the device's limit; the model is then not
  /// added.
  pub(crate) fn add_model(
    &mut self,
    context: &mut StaticItemContext<'_>,
    handle: ProxyHandle<RenderModel>,
    model: &StaticModel,
  ) -> XrfResult {
    if self.models.is_held(handle) {
      return Err(XrfError::invalid(format!(
        "Model posted at {handle:?}, which holds one already"
      )));
    }

    let mut writer: StaticSceneWriter<'_> = StaticSceneWriter::default();
    let base: StaticGeometryBase = writer.put_geometry(
      VertexLayout::Model,
      StaticGeometrySource::Host {
        words: &model.words,
        indices: &model.indices,
      },
    );
    let vertex_count: u32 = (model.words.len() / VertexLayout::STRIDE as usize) as u32;
    let mut slots: Vec<StaticModelSlot> = Vec::new();
    // Clusters of every translucent part, which each object lists to be drawn sorted.
    let mut sorted: Vec<StaticClusterRun> = Vec::new();
    let mut sight: StaticSight = StaticSight::default();

    for part in &model.parts {
      let Some(StaticSurfaceUse {
        surface,
        class,
        material_type,
        passes,
        ..
      }) = self.surfaces.resolve_model(
        StaticSurfaceRequest {
          surface: &part.surface,
          descriptor: part.descriptor.as_ref(),
        },
        context.textures,
        context.source,
      )
      else {
        continue;
      };
      let batch: StaticBatch = StaticBatch::new(VertexLayout::Model, class, material_type);

      if class.is_deferred() && model.skin.is_none() {
        let is_cut_out: bool = class == StaticClass::CutOut;
        let densities: Vec<u32> = if is_cut_out {
          StaticTraceDensity::measure(
            VertexLayout::Model,
            &model.words,
            &model.indices[part.indices.start as usize..part.indices.end as usize],
          )
        } else {
          Vec::new()
        };
        let traced: StaticTraceGeometry = writer.put_densities(
          StaticTraceGeometry {
            layout: VertexLayout::Model,
            first_index: base.index_start + part.indices.start,
            index_count: part.indices.len() as u32,
            vertex_start: base.vertex_start,
            vertex_count,
            surface,
            is_cut_out,
            is_swaying: false,
            first_density: 0,
          },
          &densities,
        );

        writer.trace_geometries.push(traced);
      }

      // One thread culls a row's clusters in sequence, so a large part is split into several slots.
      for clusters in part.clusters.chunks(MODEL_ROW_CLUSTERS) {
        let written: StaticWrittenSlot = writer.put_slot(
          &base,
          clusters.to_vec(),
          StaticSlotDraw {
            kind: StaticSlot::LISTED,
            batch,
            surface,
            passes,
          },
          StaticSlotInfo {
            sector: StaticSlotInfo::NO_SECTOR,
            shader_id: part.surface.shader_id,
            mesh: None,
            first_place: 0,
          },
        );

        // A model's translucent parts are drawn only from this list, so the translucency pass skips them in the cull's
        // order.
        if class.is_translucent() {
          sorted.push(written.clusters);
        }

        sight |= StaticSight::of(class, passes);

        slots.push(StaticModelSlot {
          slot: written.slot,
          clusters: written.clusters.count,
          batch,
          passes,
        });
      }
    }

    if let Some(skin) = &model.skin {
      writer.skins.extend_from_slice(bytemuck::cast_slice(&skin.links));
    }

    self.surfaces.put(context.device, context.encoder);

    let surfaces: Vec<StaticModelSurfaceKey> = model
      .parts
      .iter()
      .map(|part| {
        StaticModelSurfaceKey::of(&StaticSurfaceRequest {
          surface: &part.surface,
          descriptor: part.descriptor.as_ref(),
        })
      })
      .collect();
    let spans: StaticSpans = self
      .geometry
      .allocate(context.device, context.encoder, &writer)
      .inspect_err(|_| self.surfaces.release_model(&surfaces))?;
    let first_slot: u32 = StaticSpans::get_offset(spans.slots.as_ref());
    let first_cluster: u32 = StaticSpans::get_offset(spans.clusters.as_ref());

    writer.relocate(&spans);
    self.geometry.write(&spans, &writer);
    self.note_change(Self::NOWHERE, !writer.trace_geometries.is_empty());

    self.models.insert(
      handle,
      StaticModelProxy {
        slots: slots
          .into_iter()
          .map(|it| StaticModelSlot {
            slot: first_slot + it.slot,
            ..it
          })
          .collect(),
        sorted: sorted
          .into_iter()
          .map(|run| StaticClusterRun {
            first: first_cluster + run.first,
            ..run
          })
          .collect(),
        sight,
        slot_infos: writer.slot_infos,
        cluster_slots: writer.cluster_slots,
        sphere: model.sphere,
        bounds: model.bounds,
        vertex_start: StaticSpans::get_offset(spans.words[VertexLayout::Model.get_index()].as_ref())
          + base.vertex_start,
        skin: model.skin.as_ref().map(|skin| StaticModelSkin {
          first_link: StaticSpans::get_offset(spans.skins.as_ref()),
          bones: skin.bones,
        }),
        trace_geometries: writer.trace_geometries,
        spans,
        surfaces,
      },
    );

    Ok(())
  }

  /// Removes a model with every object that uses it, and frees its ranges and the surfaces it alone uses. Returns false
  /// if it is already gone.
  pub(crate) fn remove_model(&mut self, handle: ProxyHandle<RenderModel>) -> bool {
    if !self.models.contains(handle) {
      return false;
    }

    for object in self.objects.list_standing(handle) {
      self.remove_object(object);
    }

    self.note_change(Self::NOWHERE, self.is_model_traced(handle));

    if let Some(model) = self.models.remove(handle) {
      self.geometry.release(model.spans);
      self.surfaces.release_model(&model.surfaces);
    }

    true
  }

  /// Returns every texture slot a model samples, repeats included; none for a model not held.
  pub(crate) fn list_model_texture_slots(&self, handle: ProxyHandle<RenderModel>) -> impl Iterator<Item = u32> + '_ {
    self
      .models
      .get(handle)
      .into_iter()
      .flat_map(|model| self.surfaces.list_model_texture_slots(&model.surfaces))
  }

  /// Returns the largest axis scale of a matrix, by which a moved sphere grows.
  pub(crate) fn get_scale(matrix: &Mat4) -> f32 {
    [matrix.x_axis, matrix.y_axis, matrix.z_axis]
      .iter()
      .map(|axis| axis.truncate().length())
      .fold(0.0, f32::max)
  }

  /// Packs a spawned object's lighting for its place: cube faces as bytes, `+x +y +z -x` in `x` and `-y -z` in `y`, the
  /// sky share's bits in `z`, and one in `w`.
  pub(super) fn pack_cube(StaticObjectHemisphere { cube, sky }: StaticObjectHemisphere) -> UVec4 {
    let bytes: [u32; 6] = cube.map(|face| (face.clamp(0.0, 1.0) * 255.0).round() as u32);

    UVec4::new(
      bytes[0] | (bytes[1] << 8) | (bytes[2] << 16) | (bytes[3] << 24),
      bytes[4] | (bytes[5] << 8),
      sky.to_bits(),
      1,
    )
  }
}
