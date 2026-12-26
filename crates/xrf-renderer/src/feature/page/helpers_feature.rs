use xrf_math::glam::Vec3;
use xrf_renderer_contract::RenderHelperOptions;
use xrf_renderer_core::{
  BufferInit, FrameGraph, GraphBuffer, GraphBufferAccess, GraphColorAttachment, GraphDepthAttachment, GraphTexture,
  GraphTextureDescriptor,
};

use crate::feature::page::present_marks::PresentMarks;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::draw::static_mark_draw::StaticMarkDraw;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::jitter_guard::JitterGuard;
use crate::frame::targets::view_targets::ViewTargets;
use crate::scene::level::page::helpers::gpu::helper_buffer::HelperBuffer;
use crate::scene::level::page::helpers::gpu::helper_icon_instance::HelperIconInstance;
use crate::scene::level::page::helpers::gpu::helper_vertex::HelperVertex;
use crate::scene::level::page::helpers::level_helper_icon::LevelHelperIcon;
use crate::scene::level::page::helpers::level_helper_object::LevelHelperObject;
use crate::scene::level::page::helpers::level_helpers::LevelHelpers;
use crate::scene::level::page::helpers::view::helper_draws::HelperDraws;
use crate::scene::level::page::helpers::view::helper_marks_pass::HelperMarksPass;
use crate::scene::level::page::helpers::view::helper_part::HelperPart;
use crate::scene::level::page::helpers::view::helper_part_draws::HelperPartDraws;
use crate::scene::level::page::helpers::view::helper_sources::HelperSources;
use crate::scene::static_scene::item::object::static_object_box::StaticObjectBox;

/// Helpers of a view: the wires and icons its options keep, and marks on spawned models.
///
/// Selected, hovered, sounding and carried objects build separately, so hovering or moving rebuilds only a few wires.
#[derive(Default)]
pub(crate) struct HelpersFeature {
  /// Wires and icons of every kept standing object, drawn without highlights.
  every: Option<HelperBuild>,
  /// Wires and icons of every kept carried object, drawn without highlights.
  moving: Option<HelperBuild>,
  /// Wires, boxes and icons of the selected, hovered and sounding objects, never dimmed when hidden. The selected and
  /// hovered ones never fade.
  singled: Option<HelperBuild>,
  /// Places and colours of the marked models, bound for the helper marks pass.
  marks: Option<HelperMarks>,
  /// Whether the present pass fades everything no helper covers.
  is_rest_faded: bool,
}

impl HelpersFeature {
  /// Rebuilds the wires, icons and marks whose helpers, objects, positions or options changed. Builds nothing while
  /// helpers are off.
  pub(crate) fn set(&mut self, device: &wgpu::Device, sources: HelperSources<'_>) {
    let HelperSources {
      helpers,
      sounding,
      statics,
      options,
      marks_layout,
    } = sources;
    let boxes = |object: u32| statics.get_object_box(object);

    // Compare each part with its sources before copying anything, as most frames change nothing.
    if !HelperBuild::is_current(self.singled.as_ref(), sources, HelperPart::Singled) {
      self.singled = Some(HelperBuild::new(
        device,
        HelperBuildKey::of(sources, options.clone(), sounding),
        HelperBuild::build(helpers, options, sounding, HelperPart::Singled, boxes),
      ));
    }

    let is_moving_current: bool = HelperBuild::is_current(self.moving.as_ref(), sources, HelperPart::Moving);
    let is_every_current: bool = HelperBuild::is_current(self.every.as_ref(), sources, HelperPart::Every);

    if is_moving_current && is_every_current {
      return;
    }

    let unsingled: RenderHelperOptions = RenderHelperOptions {
      selected: Vec::new(),
      hovered: None,
      ..options.clone()
    };

    if !is_moving_current {
      self.moving = Some(HelperBuild::new(
        device,
        HelperBuildKey::of(sources, unsingled.clone(), &[]),
        HelperBuild::build(helpers, &unsingled, &[], HelperPart::Moving, boxes),
      ));
    }

    if is_every_current {
      return;
    }

    let marks: Vec<[u32; 2]> = Self::list_marks(helpers, &unsingled, |object| statics.get_object_place(object));
    let geometry: HelperGeometry = HelperBuild::build(helpers, &unsingled, &[], HelperPart::Every, boxes);

    self.is_rest_faded = options.is_shown && options.is_rest_faded;
    self.every = Some(HelperBuild::new(
      device,
      HelperBuildKey::of(sources, unsingled, &[]),
      geometry,
    ));
    self.marks = (!marks.is_empty()).then(|| HelperMarks::new(device, &marks, marks_layout));
  }

  /// Returns the draws: standing objects, carried ones, then highlighted ones on top.
  pub(crate) fn get_draws(&self) -> HelperDraws<'_> {
    HelperDraws {
      every: HelperBuild::get_draws(self.every.as_ref()),
      moving: HelperBuild::get_draws(self.moving.as_ref()),
      singled: HelperBuild::get_draws(self.singled.as_ref()),
    }
  }

  /// Returns the bound places and colours of the marked models, or `None` when no model is marked.
  pub(crate) fn get_marks(&self) -> Option<&wgpu::BindGroup> {
    self.marks.as_ref().map(|marks| &marks.group)
  }

  /// Returns the marks for the present pass: whether any model is marked, and whether the rest fades.
  pub(crate) fn get_present_marks(&self) -> PresentMarks {
    PresentMarks {
      is_marked: self.marks.is_some(),
      is_rest_faded: self.is_rest_faded,
    }
  }

  /// Adds the helper marks pass and returns its target, or `None` when no model is marked.
  ///
  /// The pass draws the visible clusters of the spawned models again over the view's depth, at the drawn size, and
  /// keeps each marked model's colour where its fragment is the visible one.
  pub(crate) fn add_marks_pass<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    pass: HelperMarksPass<'a, '_>,
  ) -> Option<GraphTexture> {
    let marks: &'a wgpu::BindGroup = self.get_marks()?;
    let HelperMarksPass {
      gbuffer,
      view,
      textures,
      scene,
      handles,
    } = pass;
    let (width, height) = handles.size;
    let target: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "helper marks",
      width,
      height,
      ViewTargets::MARKS,
    ));
    let draws: StaticDraws = scene.get_camera_draws();
    let args: [GraphBuffer; 2] = [scene.args, scene.late];

    // Drawn after the resolve, so no history smears it, and through the same jittered camera as the depth it is tested
    // against.
    StaticDraws::declare_layouts(
      graph
        .add_raster_pass("helper marks")
        .tag(JitterGuard::READS_DEPTH)
        .color(GraphColorAttachment::new(
          target,
          wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
        ))
        .depth(GraphDepthAttachment::new_read_only(handles.depth))
        .buffer(args[0], GraphBufferAccess::Indirect)
        .buffer(args[1], GraphBufferAccess::Indirect),
      &draws.layouts,
    )
    .record(move |context| {
      let args: [&wgpu::Buffer; 2] = args.map(|args| context.get_buffer(args));

      gbuffer.mark(
        context,
        StaticMarkDraw {
          view,
          draws: &draws,
          textures,
          marks,
          args: &args,
        },
      );
    });

    Some(target)
  }

  /// Lists the objects of `helpers` that `options` draws in `part`: enabled, unhidden kinds, none while helpers are
  /// off.
  ///
  /// `Every` keeps standing objects, `Moving` carried ones, and `Singled` only selected, hovered or `sounding` ones.
  fn list_kept<'a>(
    helpers: &'a LevelHelpers,
    options: &'a RenderHelperOptions,
    sounding: &'a [u32],
    part: HelperPart,
  ) -> impl Iterator<Item = &'a LevelHelperObject> {
    helpers.objects.iter().filter(move |object| {
      options.is_shown
        && object.kind < u32::BITS
        && options.kinds & (1 << object.kind) != 0
        && options.hidden.binary_search(&object.id).is_err()
        && match part {
          HelperPart::Every => !object.is_carried,
          HelperPart::Moving => object.is_carried,
          HelperPart::Singled => Self::get_singled(object, options, sounding) > 0.0,
        }
    })
  }

  /// Returns whether `part` keeps a carried object, which rebuilds it on every move. It is false while every carried
  /// kind is off, as sound emitters are by default.
  pub(crate) fn is_carrying(
    helpers: &LevelHelpers,
    options: &RenderHelperOptions,
    sounding: &[u32],
    part: HelperPart,
  ) -> bool {
    Self::list_kept(helpers, options, sounding, part).any(|object| object.is_carried)
  }

  /// Returns the highlight of `object`: [`HelperVertex::SELECTED`], [`HelperVertex::HOVERED`],
  /// [`HelperVertex::SOUNDING`] or zero.
  fn get_singled(object: &LevelHelperObject, options: &RenderHelperOptions, sounding: &[u32]) -> f32 {
    if options.selected.binary_search(&object.id).is_ok() {
      HelperVertex::SELECTED
    } else if options.hovered == Some(object.id) {
      HelperVertex::HOVERED
    } else if sounding.binary_search(&object.id).is_ok() {
      HelperVertex::SOUNDING
    } else {
      0.0
    }
  }

  /// Lists the ends of every wire `options` keeps of `helpers` for `part`, with the box of a selected or hovered model
  /// from `boxes` (`StaticScene::get_object_box`).
  pub(crate) fn list_vertices(
    helpers: &LevelHelpers,
    options: &RenderHelperOptions,
    sounding: &[u32],
    part: HelperPart,
    boxes: impl Fn(u32) -> Option<StaticObjectBox>,
  ) -> Vec<HelperVertex> {
    Self::list_kept(helpers, options, sounding, part)
      .flat_map(|object: &LevelHelperObject| {
        let look: HelperLook = HelperLook::of(object, options, sounding, part);
        let boxed: Option<StaticObjectBox> = object.model.filter(|_| look.is_picked).and_then(&boxes);

        helpers.segments[object.segments.clone()]
          .iter()
          .copied()
          .chain(boxed.into_iter().flat_map(StaticObjectBox::to_edges))
          .flatten()
          .map(move |end: Vec3| HelperVertex {
            position: end.to_array(),
            color: look.color,
            fade: look.fade,
            object: object.id,
          })
      })
      .collect()
  }

  /// Lists the icons `options` keeps of `helpers` for `part`, drawn like the wires of their objects.
  pub(crate) fn list_icons(
    helpers: &LevelHelpers,
    options: &RenderHelperOptions,
    sounding: &[u32],
    part: HelperPart,
  ) -> Vec<HelperIconInstance> {
    Self::list_kept(helpers, options, sounding, part)
      .flat_map(|object: &LevelHelperObject| {
        let look: HelperLook = HelperLook::of(object, options, sounding, part);

        helpers.icons[object.icons.clone()]
          .iter()
          .map(move |icon: &LevelHelperIcon| HelperIconInstance {
            position: icon.center.to_array(),
            icon: icon.icon.get_index(),
            color: look.color,
            fade: look.fade,
            object: object.id,
            _pad: 0,
          })
      })
      .collect()
  }

  /// Lists the marked models in the scene (`StaticScene::get_object_place`), each as its place and a colour for
  /// `unpack4x8unorm`, sorted by place for the search in `fs_helper_mark`.
  pub(crate) fn list_marks(
    helpers: &LevelHelpers,
    options: &RenderHelperOptions,
    places: impl Fn(u32) -> Option<u32>,
  ) -> Vec<[u32; 2]> {
    let mut marks: Vec<[u32; 2]> = Self::list_kept(helpers, options, &[], HelperPart::Every)
      .chain(Self::list_kept(helpers, options, &[], HelperPart::Moving))
      .filter_map(|object: &LevelHelperObject| {
        let [r, g, b] = object
          .color
          .map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u32);

        Some([places(object.model?)?, r | (g << 8) | (b << 16) | (255 << 24)])
      })
      .collect();

    marks.sort_unstable_by_key(|[place, _]| *place);
    marks
  }
}

impl ViewFeature for HelpersFeature {}

/// Sources a helper part was built from.
#[derive(Debug)]
struct HelperBuildKey {
  /// Version of the scene's helper set.
  version: u64,
  /// Number of frames that moved the carried objects.
  moved: u64,
  /// Number of spawned objects added or removed, and of frames that updated a transform, which move the boxes.
  contents: usize,
  transform_updates: usize,
  options: RenderHelperOptions,
  sounding: Vec<u32>,
}

impl HelperBuildKey {
  /// Returns the key of `sources` built under `options` and `sounding`.
  fn of(sources: HelperSources<'_>, options: RenderHelperOptions, sounding: &[u32]) -> Self {
    Self {
      version: sources.helpers.version,
      moved: sources.helpers.moved,
      contents: sources.statics.get_contents(),
      transform_updates: sources.statics.get_transform_updates(),
      options,
      sounding: sounding.to_vec(),
    }
  }

  /// Returns whether a `part` built from this key still matches `sources`.
  ///
  /// Builds without carried objects ignore movement, and the `Every` and `Moving` parts ignore selection, hover and
  /// sounds.
  fn is_of(&self, sources: HelperSources<'_>, part: HelperPart, is_carrying: bool) -> bool {
    self.version == sources.helpers.version
      && self.contents == sources.statics.get_contents()
      && self.transform_updates == sources.statics.get_transform_updates()
      && (!is_carrying || self.moved == sources.helpers.moved)
      && match part {
        HelperPart::Singled => self.options == *sources.options && self.sounding == sources.sounding,
        HelperPart::Every | HelperPart::Moving => {
          Self::is_unsingled_of(&self.options, sources.options) && self.sounding.is_empty()
        }
      }
  }

  /// Returns whether `built` equals `options` with nothing selected or hovered.
  fn is_unsingled_of(built: &RenderHelperOptions, options: &RenderHelperOptions) -> bool {
    let RenderHelperOptions {
      is_shown,
      kinds,
      hidden,
      selected: _,
      hovered: _,
      occluded_strength,
      distance_scale,
      is_rest_faded,
    } = options;

    built.selected.is_empty()
      && built.hovered.is_none()
      && built.is_shown == *is_shown
      && built.kinds == *kinds
      && built.hidden == *hidden
      && built.occluded_strength == *occluded_strength
      && built.distance_scale == *distance_scale
      && built.is_rest_faded == *is_rest_faded
  }
}

/// Built helper part: its key, whether it holds a carried object, and its wire and icon buffers.
struct HelperBuild {
  key: HelperBuildKey,
  is_carrying: bool,
  wires: Option<HelperBuffer>,
  icons: Option<HelperBuffer>,
}

impl HelperBuild {
  /// Creates the buffers of `geometry`, built from `key`.
  fn new(device: &wgpu::Device, key: HelperBuildKey, geometry: HelperGeometry) -> Self {
    Self {
      key,
      is_carrying: geometry.is_carrying,
      wires: HelperBuffer::new(device, "helper wires", &geometry.wires),
      icons: HelperBuffer::new(device, "helper icons", &geometry.icons),
    }
  }

  /// Builds the wire ends, boxes included, and icons of `part`, noting whether any object is carried.
  fn build(
    helpers: &LevelHelpers,
    options: &RenderHelperOptions,
    sounding: &[u32],
    part: HelperPart,
    boxes: impl Fn(u32) -> Option<StaticObjectBox>,
  ) -> HelperGeometry {
    HelperGeometry {
      wires: HelpersFeature::list_vertices(helpers, options, sounding, part, boxes),
      icons: HelpersFeature::list_icons(helpers, options, sounding, part),
      is_carrying: HelpersFeature::is_carrying(helpers, options, sounding, part),
    }
  }

  /// Returns whether `built` is an up-to-date `part` of `sources`.
  fn is_current(built: Option<&Self>, sources: HelperSources<'_>, part: HelperPart) -> bool {
    built.is_some_and(|built| built.key.is_of(sources, part, built.is_carrying))
  }

  /// Returns the draws of `built`, empty when it was never built.
  fn get_draws(built: Option<&Self>) -> HelperPartDraws<'_> {
    built.map_or_else(HelperPartDraws::default, |built| HelperPartDraws {
      wires: built.wires.as_ref(),
      icons: built.icons.as_ref(),
    })
  }
}

/// Helper part before upload: wire ends, two per segment, icon instances, and whether it holds a carried object.
struct HelperGeometry {
  wires: Vec<HelperVertex>,
  icons: Vec<HelperIconInstance>,
  is_carrying: bool,
}

/// Places and colours of the marked models, bound for the helper marks pass. The bind group keeps the buffer alive.
struct HelperMarks {
  group: wgpu::BindGroup,
}

impl HelperMarks {
  /// Uploads `marks` and binds them by `layout`.
  fn new(device: &wgpu::Device, marks: &[[u32; 2]], layout: &wgpu::BindGroupLayout) -> Self {
    let buffer: wgpu::Buffer = BufferInit::create(
      device,
      &wgpu::util::BufferInitDescriptor {
        label: Some("helper marks"),
        contents: bytemuck::cast_slice(marks),
        usage: wgpu::BufferUsages::STORAGE,
      },
    );
    let group: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("helper marks"),
      layout,
      entries: &[wgpu::BindGroupEntry {
        binding: 0,
        resource: buffer.as_entire_binding(),
      }],
    });

    Self { group }
  }
}

/// Appearance of an object's helpers in a part.
#[derive(Clone, Copy)]
struct HelperLook {
  /// Colour, with the highlight in alpha, zero in the part of every object.
  color: [f32; 4],
  /// Distance the helper fades out by, zero for a selected or hovered one, then its strength when hidden.
  fade: [f32; 2],
  /// Whether the object is selected or hovered, which draws its model's box.
  is_picked: bool,
}

impl HelperLook {
  /// Returns the appearance of `object` in `part`.
  fn of(object: &LevelHelperObject, options: &RenderHelperOptions, sounding: &[u32], part: HelperPart) -> Self {
    let singled: f32 = match part {
      HelperPart::Every | HelperPart::Moving => 0.0,
      HelperPart::Singled => HelpersFeature::get_singled(object, options, sounding),
    };
    let is_picked: bool = part == HelperPart::Singled && HelpersFeature::get_singled(object, options, &[]) > 0.0;
    let reach: f32 = if is_picked {
      0.0
    } else {
      object.draw_distance * options.distance_scale
    };

    Self {
      color: [object.color[0], object.color[1], object.color[2], singled],
      fade: [reach, options.occluded_strength],
      is_picked,
    }
  }
}
