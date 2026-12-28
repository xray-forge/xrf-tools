use xrf_math::glam::Vec3;
use xrf_renderer_contract::RenderOverlay;
use xrf_renderer_core::{BufferInit, FrameEncoder};

use crate::scene::level::page::skeleton_style::SkeletonStyle;

/// GPU vertices and instances of a viewport's overlays: triangles, line segments, points and the sun's disc, uploaded
/// once per set, and the skeleton's segments, written every frame.
pub(crate) struct LevelOverlays {
  /// Version of the overlay set they were built from.
  pub version: u64,
  /// Vertices of the triangles and their count. Each holds its position, then its colour and opacity.
  pub triangles: Option<(wgpu::Buffer, u32)>,
  /// Line segments and their count. Each end holds its position, its colour with one in `w` when depth tested, and its
  /// width in CSS pixels.
  pub lines: Option<(wgpu::Buffer, u32)>,
  /// Points and their count. Each holds its position and size in CSS pixels, then its colour with one in `w` when depth
  /// tested.
  pub points: Option<(wgpu::Buffer, u32)>,
  /// Colour, then size in CSS pixels.
  pub sun: Option<wgpu::Buffer>,
  /// Style of the skeleton, while the set draws one.
  pub skeleton: Option<SkeletonStyle>,
  /// This frame's skeleton segments, packed as in `lines`, in a buffer reused while they fit.
  pub skeleton_lines: Option<(wgpu::Buffer, u32)>,
}

impl LevelOverlays {
  /// Floats in a triangle's vertex: position, colour, then opacity.
  pub(crate) const TRIANGLE_VERTEX_FLOATS: usize = 7;
  /// Floats in a line's end: position, then colour with the depth test in `w`, then width.
  pub(crate) const LINE_END_FLOATS: usize = 8;
  /// Floats in a line segment: two ends.
  pub(crate) const LINE_FLOATS: usize = 2 * Self::LINE_END_FLOATS;
  /// Floats in a point: position and size, then colour with the depth test in `w`.
  pub(crate) const POINT_FLOATS: usize = 8;
  /// Floats in the sun: colour, then size in CSS pixels.
  pub(crate) const SUN_FLOATS: usize = 4;

  pub(crate) fn new(device: &wgpu::Device, overlays: &[RenderOverlay], version: u64) -> Self {
    let mut triangle_vertices: Vec<[f32; Self::TRIANGLE_VERTEX_FLOATS]> = Vec::new();
    let mut lines: Vec<[f32; Self::LINE_FLOATS]> = Vec::new();
    let mut points: Vec<[f32; Self::POINT_FLOATS]> = Vec::new();
    let mut sun: Option<[f32; Self::SUN_FLOATS]> = None;
    let mut skeleton: Option<SkeletonStyle> = None;

    for overlay in overlays {
      match overlay {
        RenderOverlay::Lines {
          segments,
          width,
          is_depth_tested,
        } => {
          let tested: f32 = f32::from(u8::from(*is_depth_tested));

          lines.extend(
            segments
              .iter()
              .map(|segment| Self::pack_line(segment.ends, segment.colors, tested, *width)),
          );
        }
        RenderOverlay::Triangles {
          triangles,
          color: [red, green, blue],
          opacity,
        } => {
          triangle_vertices.extend(
            triangles
              .as_flattened()
              .iter()
              .map(|[x, y, z]| [*x, *y, *z, *red, *green, *blue, *opacity]),
          );
        }
        RenderOverlay::Points {
          positions,
          color,
          size,
          is_depth_tested,
        } => {
          let tested: f32 = f32::from(u8::from(*is_depth_tested));

          points.extend(
            positions
              .iter()
              .map(|it| [it[0], it[1], it[2], *size, color[0], color[1], color[2], tested]),
          );
        }
        RenderOverlay::Sun { color, size } => sun = Some([color[0], color[1], color[2], *size]),
        RenderOverlay::Skeleton {
          color,
          width,
          is_depth_tested,
        } => {
          skeleton = Some(SkeletonStyle {
            color: *color,
            width: *width,
            is_depth_tested: *is_depth_tested,
          });
        }
      }
    }

    Self {
      version,
      triangles: Self::create_vertices(device, "overlay triangles", &triangle_vertices),
      lines: Self::create_vertices(device, "overlay lines", &lines),
      points: Self::create_vertices(device, "overlay points", &points),
      sun: sun.map(|sun| {
        BufferInit::create(
          device,
          &wgpu::util::BufferInitDescriptor {
            label: Some("overlay sun"),
            contents: bytemuck::cast_slice(&sun),
            usage: wgpu::BufferUsages::VERTEX,
          },
        )
      }),
      skeleton,
      skeleton_lines: None,
    }
  }

  /// Uploads this frame's skeleton segments, child then parent, in renderer space, while the set draws a skeleton.
  pub(crate) fn set_skeleton(&mut self, device: &wgpu::Device, encoder: &mut FrameEncoder, segments: &[(Vec3, Vec3)]) {
    let Some(SkeletonStyle {
      color,
      width,
      is_depth_tested,
    }) = self.skeleton
    else {
      return;
    };
    let tested: f32 = f32::from(u8::from(is_depth_tested));
    let lines: Vec<[f32; Self::LINE_FLOATS]> = segments
      .iter()
      .map(|(child, parent)| Self::pack_line([child.to_array(), parent.to_array()], [color; 2], tested, width))
      .collect();

    let bytes: &[u8] = bytemuck::cast_slice(&lines);

    if lines.is_empty() {
      self.skeleton_lines = None;

      return;
    }

    if self
      .skeleton_lines
      .as_ref()
      .is_none_or(|(buffer, _)| buffer.size() < bytes.len() as u64)
    {
      let buffer: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("overlay skeleton"),
        size: (bytes.len() as u64).next_power_of_two(),
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
      });

      self.skeleton_lines = Some((buffer, 0));
    }

    if let Some((buffer, count)) = &mut self.skeleton_lines {
      encoder.write_buffer(buffer, 0, bytes);
      *count = lines.len() as u32;
    }
  }

  /// Packs a segment for the line pipeline: each end's position, colour with `tested` in `w`, and `width`.
  fn pack_line(ends: [[f32; 3]; 2], colors: [[f32; 3]; 2], tested: f32, width: f32) -> [f32; Self::LINE_FLOATS] {
    let [[ax, ay, az], [bx, by, bz]] = ends;
    let [[ar, ag, ab], [br, bg, bb]] = colors;

    [
      ax, ay, az, ar, ag, ab, tested, width, bx, by, bz, br, bg, bb, tested, width,
    ]
  }

  /// Creates a vertex buffer of the items with their count, or `None` for no items.
  fn create_vertices<T: bytemuck::Pod>(
    device: &wgpu::Device,
    label: &str,
    vertices: &[T],
  ) -> Option<(wgpu::Buffer, u32)> {
    (!vertices.is_empty()).then(|| {
      (
        BufferInit::create(
          device,
          &wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
          },
        ),
        vertices.len() as u32,
      )
    })
  }
}
