use xrf_collections::BTreeSet;
use xrf_math::glam::Vec4;
use xrf_renderer_core::BufferInit;

use crate::feature::tracing::reflections::draw::denoiser_tile_mask::DenoiserTileMask;
use crate::feature::tracing::reflections::draw::reflection_pass::ReflectionPass;
use crate::feature::tracing::reflections::draw::reflection_stage::ReflectionStage;
use crate::feature::tracing::reflections::trace::denoiser_tile_list::DenoiserTileList;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::shader::fixtures::{get_constant, get_float_constant, get_vector_constant};
use crate::tests::shader::gpu_probe::run_gpu_probe;
use crate::tests::support::test_context::create_test_context;

/// The targets a stage draws its tiles over, as the probe tells them apart: at the traced size, the average's, the
/// frame's.
const TRACED: f32 = 0.0;
const AVERAGE: f32 = 1.0;
const FRAME: f32 = 2.0;

/// The rects `common/denoiser_tiles` gives the masks' quads for each of `entries` (a tile's column and row, or none for the whole target)
/// in the target `kind` names, `size` its traced size or, for the frame's, the frame's, `ratio` frame pixels a traced
/// pixel: least corner, then most. None without a GPU to run them on.
fn tile_rects(kind: f32, size: (u32, u32), ratio: u32, entries: &[Option<(u32, u32)>]) -> Option<Vec<[f32; 4]>> {
  let cases: Vec<(Vec4, Vec4)> = entries
    .iter()
    .flat_map(|entry| {
      let (tile, whole): ((u32, u32), f32) = entry.map_or(((0, 0), 1.0), |tile| (tile, 0.0));

      [0.0, 1.0].map(|corner| {
        (
          Vec4::new(tile.0 as f32, tile.1 as f32, size.0 as f32, size.1 as f32),
          Vec4::new(kind, ratio as f32, corner, whole),
        )
      })
    })
    .collect();
  let body: &str = "let tile: u32 = u32(first.x) | (u32(first.y) << 16u);
  let entry: u32 = select(tile, DENOISER_TILE_WHOLE, second.w > 0.5);
  let size: vec2<u32> = vec2<u32>(u32(first.z), u32(first.w));
  var rect: vec4<f32> = frame_tile_rect(entry, size, second.y);

  if (second.x == 0.0) {
    rect = traced_tile_rect(entry, size);
  } else if (second.x == 1.0) {
    rect = average_tile_rect(entry, size);
  }

  answer = select(vec3<f32>(rect.xy, 0.0), vec3<f32>(rect.zw, 0.0), second.z > 0.5);";
  let corners = run_gpu_probe("common/denoiser_tiles", body, &cases)?;

  Some(
    corners
      .chunks(2)
      .map(|corner| [corner[0].x, corner[0].y, corner[1].x, corner[1].y])
      .collect(),
  )
}

/// A target the raster test shades, `MASKED_SIZE` texels at the traced size, in the stages' half floats
/// (`ReflectionPass::PREFILTERED`), a row of them a whole number of a copy's row alignment.
const MASKED_SIZE: (u32, u32) = (64, 40);
const TEXEL_BYTES: u32 = 8;

/// Marks a mask at the traced size by `entries` through the quads, depth and indirect draw the denoiser's masks take,
/// then draws a full-screen triangle depth tested as a stage is into a target cleared to the untraced alpha: whether
/// each texel shaded, row by row. None without a GPU to draw on.
fn shade_through_mask(entries: &[u32]) -> Option<Vec<bool>> {
  let context = create_test_context("to draw the denoiser's tile masks")?;
  let (device, queue) = (&context.device, &context.queue);
  let (width, height): (u32, u32) = MASKED_SIZE;
  let scope: wgpu::ErrorScopeGuard = device.push_error_scope(wgpu::ErrorFilter::Validation);
  let source: String = ShaderLibrary::default().compose("common/denoiser_tiles").unwrap()
    + &format!(
      r#"
@group(0) @binding(0) var<storage, read> test_tiles: array<u32>;

@vertex
fn vs_test_mask(@builtin(vertex_index) vertex: u32, @builtin(instance_index) instance: u32) -> FullscreenVarying {{
  let size: vec2<u32> = vec2<u32>({width}u, {height}u);

  return denoiser_tile_vertex(vertex, traced_tile_rect(test_tiles[instance], size), vec2<f32>(size));
}}

@fragment
fn fs_test_shade() -> @location(0) vec4<f32> {{
  return vec4<f32>(1.0);
}}
"#
    );
  let module: wgpu::ShaderModule = device.create_shader_module(wgpu::ShaderModuleDescriptor {
    label: Some("denoiser tile mask test"),
    source: wgpu::ShaderSource::Wgsl(source.into()),
  });
  let marked: wgpu::DepthStencilState = wgpu::DepthStencilState {
    format: DenoiserTileMask::FORMAT,
    depth_write_enabled: Some(true),
    depth_compare: Some(wgpu::CompareFunction::Always),
    stencil: Default::default(),
    bias: Default::default(),
  };
  let pipeline = |vertex: &str, fragment: Option<&str>, depth: wgpu::DepthStencilState| -> wgpu::RenderPipeline {
    let targets: [Option<wgpu::ColorTargetState>; 1] = [Some(ReflectionPass::PREFILTERED.into())];

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
      label: Some("denoiser tile mask test"),
      layout: None,
      vertex: wgpu::VertexState {
        module: &module,
        entry_point: Some(vertex),
        compilation_options: Default::default(),
        buffers: &[],
      },
      primitive: Default::default(),
      depth_stencil: Some(depth),
      multisample: Default::default(),
      fragment: fragment.map(|entry| wgpu::FragmentState {
        module: &module,
        entry_point: Some(entry),
        compilation_options: Default::default(),
        targets: &targets,
      }),
      multiview_mask: None,
      cache: None,
    })
  };
  let mark: wgpu::RenderPipeline = pipeline("vs_test_mask", None, marked.clone());
  let shade: wgpu::RenderPipeline = pipeline(
    "vs_fullscreen",
    Some("fs_test_shade"),
    wgpu::DepthStencilState {
      depth_write_enabled: Some(false),
      depth_compare: Some(wgpu::CompareFunction::Less),
      ..marked
    },
  );
  let buffer = |contents: &[u32], usage: wgpu::BufferUsages| -> wgpu::Buffer {
    BufferInit::create(
      device,
      &wgpu::util::BufferInitDescriptor {
        label: None,
        contents: bytemuck::cast_slice(contents),
        usage,
      },
    )
  };
  let tiles: wgpu::Buffer = buffer(
    if entries.is_empty() { &[0] } else { entries },
    wgpu::BufferUsages::STORAGE,
  );
  let args: wgpu::Buffer = buffer(
    &[DenoiserTileList::QUAD_VERTICES, entries.len() as u32, 0, 0],
    wgpu::BufferUsages::INDIRECT,
  );
  let texture = |format: wgpu::TextureFormat, usage: wgpu::TextureUsages| -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
      label: None,
      size: wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format,
      usage,
      view_formats: &[],
      texture_binding_view_dimension: None,
    })
  };
  let mask: wgpu::Texture = texture(DenoiserTileMask::FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT);
  let target: wgpu::Texture = texture(
    ReflectionPass::PREFILTERED,
    wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
  );
  let (mask_view, target_view): (wgpu::TextureView, wgpu::TextureView) = (
    mask.create_view(&Default::default()),
    target.create_view(&Default::default()),
  );
  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: None,
    size: u64::from(width * height * TEXEL_BYTES),
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let group: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: None,
    layout: &mark.get_bind_group_layout(0),
    entries: &[wgpu::BindGroupEntry {
      binding: 0,
      resource: tiles.as_entire_binding(),
    }],
  });
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

  {
    let mut pass: wgpu::RenderPass<'_> = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
        view: &mask_view,
        depth_ops: Some(wgpu::Operations {
          load: wgpu::LoadOp::Clear(0.0),
          store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
      }),
      ..Default::default()
    });

    pass.set_pipeline(&mark);
    pass.set_bind_group(0, &group, &[]);
    pass.draw_indirect(&args, 0);
  }

  {
    let mut pass: wgpu::RenderPass<'_> = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      color_attachments: &[Some(wgpu::RenderPassColorAttachment {
        view: &target_view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
          load: wgpu::LoadOp::Clear(ReflectionPass::UNTRACED_CLEAR),
          store: wgpu::StoreOp::Store,
        },
      })],
      depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
        view: &mask_view,
        depth_ops: None,
        stencil_ops: None,
      }),
      ..Default::default()
    });

    pass.set_pipeline(&shade);
    pass.draw(0..3, 0..1);
  }

  encoder.copy_texture_to_buffer(
    target.as_image_copy(),
    wgpu::TexelCopyBufferInfo {
      buffer: &readback,
      layout: wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(width * TEXEL_BYTES),
        rows_per_image: Some(height),
      },
    },
    wgpu::Extent3d {
      width,
      height,
      depth_or_array_layers: 1,
    },
  );
  queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let shaded: Vec<u16> = bytemuck::cast_slice(&readback.slice(..).get_mapped_range().unwrap()).to_vec();

  if let Some(error) = pollster::block_on(scope.pop()) {
    panic!("The denoiser's tile mask does not draw: {error}");
  }

  // A texel's alpha as a half float: one where the stage shaded it, minus one where it kept the clear.
  Some(
    shaded
      .chunks(4)
      .map(|texel| {
        assert!(texel[3] == 0x3c00 || texel[3] == 0xbc00, "{texel:x?}");

        texel[3] == 0x3c00
      })
      .collect(),
  )
}

/// Whether a rect a quad draws covers a texel: its centre within the rect, as the rasteriser takes it.
fn covers(rect: &[f32; 4], (x, y): (u32, u32)) -> bool {
  let (centre_x, centre_y): (f32, f32) = (x as f32 + 0.5, y as f32 + 0.5);

  rect[0] <= centre_x && centre_x < rect[2] && rect[1] <= centre_y && centre_y < rect[3]
}

fn every_texel((width, height): (u32, u32)) -> impl Iterator<Item = (u32, u32)> {
  (0..height).flat_map(move |y| (0..width).map(move |x| (x, y)))
}

/// Whether the upscale reads a traced pixel of `marked` for a frame `pixel`: below the frame's size the four traced
/// pixels from the one it falls in, held to the trace; at it, its own (`fs_upscale`).
fn is_upscale_reached(pixel: (u32, u32), ratio: u32, traced: (u32, u32), marked: &BTreeSet<(u32, u32)>) -> bool {
  let base: (u32, u32) = (pixel.0 / ratio, pixel.1 / ratio);

  if ratio == 1 {
    return marked.contains(&base);
  }

  [(0, 0), (1, 0), (0, 1), (1, 1)]
    .iter()
    .any(|(x, y)| marked.contains(&((base.0 + x).min(traced.0 - 1), (base.1 + y).min(traced.1 - 1))))
}

// What WGSL declares by hand of the list is held to Rust: the tile is the budgeted trace's workgroup, the trace counts
// its tiles into the indirect draw's instances, and the whole target's entry is Rust's.
#[test]
fn the_tile_list_is_laid_out_as_rust_lays_it_out() {
  let library: ShaderLibrary = ShaderLibrary::default();

  assert_eq!(
    get_constant(&library, "common/denoiser_tiles", "DENOISER_TILE"),
    ReflectionPass::BUDGET_TILE
  );
  assert_eq!(
    get_constant(&library, "frame/reflections", "BUDGET_TILE"),
    ReflectionPass::BUDGET_TILE
  );
  assert_eq!(
    get_constant(&library, "common/denoiser_tiles", "DENOISER_AVERAGE_RATIO"),
    ReflectionPass::AVERAGE_RATIO
  );
  assert_eq!(
    get_constant(&library, "common/denoiser_tiles", "DENOISER_TILE_WHOLE"),
    DenoiserTileList::WHOLE
  );
  assert_eq!(
    get_constant(&library, "common/denoiser_tiles", "DENOISER_TILE_INSTANCES") as usize,
    std::mem::offset_of!(wgpu::util::DrawIndirectArgs, instance_count) / size_of::<u32>()
  );
}

// A list has room for a tile per budgeted workgroup, and a tile's column and row each fit their sixteen bits at the
// largest frames.
#[test]
fn holds_a_tile_for_every_workgroup_the_trace_dispatches() {
  for (width, height) in [(3840, 2160), (1920, 1080), (7680, 4320), (37, 23), (1, 1)] {
    let tile: u32 = ReflectionPass::BUDGET_TILE;

    assert_eq!(
      DenoiserTileList::get_capacity((width, height)),
      width.div_ceil(tile) * height.div_ceil(tile),
      "{width} x {height}"
    );
    assert!(width.div_ceil(tile) <= 1 << 16 && height.div_ceil(tile) <= 1 << 16);
  }

  assert_eq!(DenoiserTileList::get_capacity((0, 0)), 1, "the whole target's entry");
}

// The budgeted trace's list starts each frame with no instance, so a frame where nothing traces marks no mask and its
// stages shade nothing; the fragment trace's holds the whole target's one entry, so its stages shade the whole frame.
#[test]
fn an_idle_frame_marks_no_tile_and_a_frame_listing_none_marks_the_whole() {
  let [listed, whole, entry]: [&[u32]; 3] = [
    &DenoiserTileList::RESET[0..4],
    &DenoiserTileList::RESET[4..8],
    &DenoiserTileList::RESET[8..],
  ];

  assert_eq!(listed, [6, 0, 0, 0]);
  assert_eq!(whole, [6, 1, 0, 0]);
  assert_eq!(entry, [DenoiserTileList::WHOLE]);
  assert_eq!(DenoiserTileList::QUAD_VERTICES, 6);
}

// Each stage is tested against the mask at its targets' size: the traced size for the guide, reproject, prefilter and
// resolve, the average's for the average, the frame's for the upscale; a tile's quad stands past the full-screen
// triangle's none, which the stages' depth test lets through only before it.
#[test]
fn tests_each_stage_against_the_mask_at_its_size() {
  let (traced, frame): ((u32, u32), (u32, u32)) = ((1920, 1080), (3840, 2160));
  let depth: f32 = get_float_constant(
    &ShaderLibrary::default(),
    "common/denoiser_tiles",
    "DENOISER_TILE_DEPTH",
  );

  assert!(depth > 0.0 && depth < 1.0, "{depth}");

  for (stage, mask, size) in [
    (ReflectionStage::Guide, DenoiserTileMask::Traced, traced),
    (ReflectionStage::Reproject, DenoiserTileMask::Traced, traced),
    (ReflectionStage::Prefilter, DenoiserTileMask::Traced, traced),
    (ReflectionStage::Resolve, DenoiserTileMask::Traced, traced),
    (ReflectionStage::Average, DenoiserTileMask::Average, (240, 135)),
    (ReflectionStage::Upscale, DenoiserTileMask::Frame, frame),
  ] {
    assert_eq!(stage.get_mask(), mask, "{stage:?}");
    assert_eq!(mask.get_size(traced, frame), size, "{stage:?}");
  }

  let masks: [DenoiserTileMask; 3] = [
    DenoiserTileMask::Traced,
    DenoiserTileMask::Average,
    DenoiserTileMask::Frame,
  ];

  assert_eq!(
    masks
      .map(DenoiserTileMask::get_pass)
      .iter()
      .collect::<BTreeSet<_>>()
      .len(),
    masks.len(),
    "each mask's time is reported apart"
  );
  assert!(DenoiserTileMask::FORMAT.has_depth_aspect());
}

// A stage writes the untraced texel where nothing is traced, which combine reads; a target is cleared to the same,
// the one-texel stand-in's minus one (half `0xbc00`) in its alpha.
#[test]
fn clears_to_the_untraced_texel_combine_reads() {
  let untraced: Vec<f32> = get_vector_constant(&ShaderLibrary::default(), "frame/reflections", "UNTRACED");
  let clear: wgpu::Color = ReflectionPass::UNTRACED_CLEAR;

  assert_eq!(
    untraced,
    [clear.r as f32, clear.g as f32, clear.b as f32, clear.a as f32]
  );
  assert_eq!(untraced, [0.0, 0.0, 0.0, -1.0]);
}

// A stage shades exactly the texels the listed tiles marked in its mask, every other keeping the untraced clear: none
// in a frame where nothing traces, every texel for the whole target's entry.
#[test]
fn a_stage_shades_only_where_a_listed_tile_marked_its_mask() {
  let (width, tile): (u32, u32) = (MASKED_SIZE.0, ReflectionPass::BUDGET_TILE);
  // Placed so a mask drawn upside down or across would mark other texels; the last stands past the target's edge.
  let listed: [(u32, u32); 3] = [(0, 0), (2, 1), (3, 2)];
  let entries: Vec<u32> = listed.iter().map(|(x, y)| x | (y << 16)).collect();
  let Some(shaded) = shade_through_mask(&entries) else {
    return;
  };

  for (x, y) in every_texel(MASKED_SIZE) {
    assert_eq!(
      shaded[(y * width + x) as usize],
      listed.contains(&(x / tile, y / tile)),
      "({x}, {y})"
    );
  }

  assert!(
    shade_through_mask(&[]).unwrap().iter().all(|is_shaded| !is_shaded),
    "an idle frame shades nothing"
  );
  assert!(
    shade_through_mask(&[DenoiserTileList::WHOLE])
      .unwrap()
      .iter()
      .all(|is_shaded| *is_shaded),
    "the whole target's entry shades every texel"
  );
}

// Every texel a traced pixel reaches is marked: the pixel itself at the traced size, its block's texel of the average,
// and every frame pixel the upscale reads it for, a traced pixel further towards the origin below the frame's size,
// the traced mask's own texels at it; and no rect leaves its target.
#[test]
fn marks_every_texel_a_traced_pixel_reaches() {
  for ratio in [1, 2, 4] {
    let frame: (u32, u32) = (75, 45);
    let traced: (u32, u32) = (frame.0.div_ceil(ratio), frame.1.div_ceil(ratio));
    let marked: BTreeSet<(u32, u32)> = [
      (0, 0),
      (15, 15),
      (16, 16),
      (16, 0),
      (31, 7),
      (traced.0 - 1, 0),
      (0, traced.1 - 1),
      (traced.0 - 1, traced.1 - 1),
    ]
    .into_iter()
    .filter(|(x, y)| *x < traced.0 && *y < traced.1)
    .collect();
    let entries: Vec<Option<(u32, u32)>> = marked
      .iter()
      .map(|(x, y)| (x / ReflectionPass::BUDGET_TILE, y / ReflectionPass::BUDGET_TILE))
      .collect::<BTreeSet<(u32, u32)>>()
      .into_iter()
      .map(Some)
      .collect();
    let Some(traced_rects) = tile_rects(TRACED, traced, ratio, &entries) else {
      return;
    };
    let average_rects: Vec<[f32; 4]> = tile_rects(AVERAGE, traced, ratio, &entries).unwrap();
    let frame_rects: Vec<[f32; 4]> = tile_rects(FRAME, frame, ratio, &entries).unwrap();
    let average: (u32, u32) = (
      traced.0.div_ceil(ReflectionPass::AVERAGE_RATIO),
      traced.1.div_ceil(ReflectionPass::AVERAGE_RATIO),
    );

    for (rects, size) in [
      (&traced_rects, traced),
      (&average_rects, average),
      (&frame_rects, frame),
    ] {
      for rect in rects {
        assert!(
          rect[0] >= 0.0 && rect[1] >= 0.0 && rect[2] <= size.0 as f32 && rect[3] <= size.1 as f32,
          "{rect:?} leaves {size:?} at ratio {ratio}"
        );
      }
    }

    for pixel in &marked {
      let block: (u32, u32) = (
        pixel.0 / ReflectionPass::AVERAGE_RATIO,
        pixel.1 / ReflectionPass::AVERAGE_RATIO,
      );

      assert!(
        traced_rects.iter().any(|rect| covers(rect, *pixel)),
        "{pixel:?} at ratio {ratio}"
      );
      assert!(
        average_rects.iter().any(|rect| covers(rect, block)),
        "{block:?} at ratio {ratio}"
      );
    }

    for pixel in every_texel(frame).filter(|pixel| is_upscale_reached(*pixel, ratio, traced, &marked)) {
      assert!(
        frame_rects.iter().any(|rect| covers(rect, pixel)),
        "{pixel:?} at ratio {ratio}"
      );
    }

    if ratio == 1 {
      assert_eq!(
        frame_rects, traced_rects,
        "the upscale shares the traced mask at the frame's size"
      );
    }
  }
}

// Where every tile traces, as in rain, the masks mark every texel of their targets and the stages shade as a plain
// full-screen pass does; the whole target's entry marks each target whole.
#[test]
fn every_tile_listed_or_the_whole_entry_marks_every_texel() {
  for ratio in [1, 2] {
    let frame: (u32, u32) = (75, 45);
    let traced: (u32, u32) = (frame.0.div_ceil(ratio), frame.1.div_ceil(ratio));
    let tile: u32 = ReflectionPass::BUDGET_TILE;
    let every: Vec<Option<(u32, u32)>> = every_texel((traced.0.div_ceil(tile), traced.1.div_ceil(tile)))
      .map(Some)
      .collect();
    let average: (u32, u32) = (
      traced.0.div_ceil(ReflectionPass::AVERAGE_RATIO),
      traced.1.div_ceil(ReflectionPass::AVERAGE_RATIO),
    );

    for (kind, size, target) in [
      (TRACED, traced, traced),
      (AVERAGE, traced, average),
      (FRAME, frame, frame),
    ] {
      let Some(rects) = tile_rects(kind, size, ratio, &every) else {
        return;
      };
      let whole: Vec<[f32; 4]> = tile_rects(kind, size, ratio, &[None]).unwrap();

      assert_eq!(
        whole,
        [[0.0, 0.0, target.0 as f32, target.1 as f32]],
        "{kind} at ratio {ratio}"
      );

      for texel in every_texel(target) {
        assert!(
          rects.iter().any(|rect| covers(rect, texel)),
          "{texel:?} of {kind} at ratio {ratio}"
        );
      }
    }
  }
}
