use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{CameraView, RenderReflectionProbeResolution};
use xrf_renderer_core::BindGroupCache;

use crate::feature::tracing::reflection_probe::reflection_probe_band::ReflectionProbeBand;
use crate::feature::tracing::reflection_probe::reflection_probe_faces::ReflectionProbeFaces;
use crate::feature::tracing::reflection_probe::reflection_probe_pass::ReflectionProbePass;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::pass::view::view_binding::ViewBinding;

mod reflection_probe_cube_frame;
mod reflection_probe_cube_passes;

/// The level around the camera as a cube, kept a face or a band a frame, lit into the prefiltered sky cube's first
/// mip, so a reflection that meets nothing on the screen reads the trees and the hills around it rather than the sky
/// alone. Every face it holds none of, as after a cut, is drawn whole in one frame.
pub(crate) struct ReflectionProbeCube {
  /// The camera each face is drawn whole and lit by, and the one a band is drawn by.
  face_views: [ViewBinding; 6],
  band_view: ViewBinding,
  /// The slot of the view's shadow culls this frame's band is culled into, where one is.
  band_slot: Option<u32>,
  /// The faces' G-buffers, while the cube is in use.
  faces: Option<ReflectionProbeFaces>,
  /// The faces this frame lights, and the face lit last, which the faces' turn goes on from; the sun's direction they
  /// are lit by.
  due: Vec<FaceDue>,
  face: u32,
  to_sun: Vec3,
  /// Texels a side the cube's faces are, as the settings ask.
  size: u32,
  /// Whether this frame's faces draw their geometry whole before they are lit.
  is_redrawn: bool,
  /// Whether this frame's offer draws every face the cube holds none of, so it holds all six once drawn.
  is_completing: bool,
  /// The band this frame draws of the face drawn again, as `commit` took it.
  band_due: Option<ReflectionProbeBand>,
  /// Whether it stands in the prefiltered cube's first mip this frame, drawn or kept: none while it rests, when the
  /// prefilter fills that mip with the sky.
  is_active: bool,
  /// Where each face was last drawn from and when it was last lit; none before it was drawn.
  drawn: [Option<FaceDrawn>; 6],
  /// The face drawn again band by band into the spare, while one is.
  redraw: Option<FaceRedraw>,
  /// Frames prepared since it was made.
  frame: u32,
  /// What this frame offered.
  offer: Option<CubeOffer>,
  /// Whether its camera cut away since it last offered, which forgets every face.
  is_cut: bool,
  /// Whether its lighting cut to another since every face was last lit, which lights them all again together.
  is_relit: bool,
}

/// The passes that draw a face whole, a band of each face, and that light one again, as the timer names them; the view's
/// shadow cull culls them with its other views. A band is named by its face, so the scheduler learns each face's own
/// cost: one looking at the sky draws next to nothing, one along the ground most of the level.
static DRAW_PASSES: [&str; 2] = [ReflectionProbePass::DRAW_PASS, ReflectionProbePass::RESOLVE_PASS];
static BAND_PASSES: [[&str; 1]; 6] = [
  ["reflection_probe band +x"],
  ["reflection_probe band -x"],
  ["reflection_probe band +y"],
  ["reflection_probe band -y"],
  ["reflection_probe band +z"],
  ["reflection_probe band -z"],
];
static LIGHT_PASSES: [&str; 1] = [ReflectionProbePass::RESOLVE_PASS];

// A face is lit again at most `REFRESH_FRAMES` and a spacing after it was last: its pass's bind groups and views must
// outlast that, or each light makes them again on the frame it runs.
const _: () = assert!(
  ((ReflectionProbeCube::REFRESH_FRAMES + ReflectionProbeCube::REFRESH_SPACING) as u64)
    < BindGroupCache::MAX_IDLE_FRAMES
);

/// Where a face was drawn from: the camera, what the scene held and its size; and the sun's direction and the frame it
/// was last lit with.
#[derive(Clone, Copy)]
struct FaceDrawn {
  position: Vec3,
  contents: usize,
  size: u32,
  to_sun: Vec3,
  lit: u32,
}

/// A face drawn again band by band: which, from where, over what the scene held at its first band, the parts drawn, and
/// the bands' turn.
#[derive(Clone, Copy)]
struct FaceRedraw {
  face: u32,
  position: Vec3,
  contents: usize,
  parts: u32,
  turn: TimeSliceTurn,
}

/// A face this frame lights, and the slot of the view's shadow culls its geometry is culled into where it is drawn
/// whole first.
#[derive(Clone, Copy)]
struct FaceDue {
  face: u32,
  slot: Option<u32>,
}

/// What a frame offers: faces lit at once, together, each drawn whole first from where the camera stands (`redrawn_at`)
/// or, none, as it was kept from where it was drawn; or the next band of the face drawn again, on its turn.
#[derive(Clone, Copy)]
enum CubeOffer {
  Faces {
    ticket: TimeSliceTicket,
    faces: [bool; 6],
    redrawn_at: Option<Vec3>,
  },
  Band,
}

impl ReflectionProbeCube {
  /// Texels a side each face's G-buffer is drawn at over the cube's: twice, averaged down, so a thin tree does not
  /// alias out of the probe; never past `DRAWN_MOST`, which bounds what the six G-buffers keep.
  pub(crate) const DRAWN_OVER: u32 = 2;
  pub(crate) const DRAWN_MOST: u32 = 1024;
  /// Metres the faces see from the camera: from past what stands about it, which the screen traces, to the whole of a
  /// level.
  const NEAR: f32 = 15.0;
  const FAR: f32 = 1200.0;
  /// Metres the camera moves before a face is drawn again; the cosine of the angle the sun turns before it is lit
  /// again, and the frames after which it is lit again whatever turned, so the weather's light comes through.
  const MOVED: f32 = 1.0;
  const SUN_TURNED: f32 = 0.9994;
  const REFRESH_FRAMES: u32 = 30;
  /// Frames between two faces lit, so the six are lit in turn across `REFRESH_FRAMES` rather than on consecutive frames,
  /// whose run overruns a GPU-bound frame's budget long enough to slow its presents for a dozen more.
  const REFRESH_SPACING: u32 = Self::REFRESH_FRAMES / 6;
  /// The parts of a face's `ReflectionProbeBand::PARTS` a band past its wait draws at least (a quarter of the face, the
  /// pace four bands kept), and frames a band waits at most.
  const PARTS_LEAST: u32 = 4;
  const BAND_WAIT_MOST: u32 = 2;
  /// Milliseconds a texel of a face drawn costs, and a face lit again, before the timer measured one.
  const DRAW_SEED: f32 = 1.1e-6;
  const LIGHT_SEED: f32 = 0.01;

  pub(crate) fn new(device: &wgpu::Device, view_layout: &wgpu::BindGroupLayout) -> Self {
    Self {
      face_views: std::array::from_fn(|_| ViewBinding::new(device, view_layout)),
      band_view: ViewBinding::new(device, view_layout),
      band_slot: None,
      faces: None,
      due: Vec::new(),
      face: 5,
      to_sun: Vec3::Y,
      size: RenderReflectionProbeResolution::R512.get_size(),
      is_redrawn: false,
      is_completing: false,
      band_due: None,
      is_active: false,
      drawn: [None; 6],
      redraw: None,
      frame: 0,
      offer: None,
      is_cut: false,
      is_relit: false,
    }
  }

  /// Whether it stands in the prefiltered cube's first mip this frame, a face drawn or all kept as they were.
  pub(crate) fn is_active(&self) -> bool {
    self.is_active
  }

  /// Whether this frame's offer draws every face the cube held none of, so the sky's refill blurs the whole cube from
  /// them in the same frame (`SkyRefill::offer`).
  pub(crate) fn is_completing(&self) -> bool {
    self.is_completing
  }

  /// Where each face was last drawn from, none for one not drawn since it was forgotten.
  #[cfg(test)]
  pub(crate) fn list_drawn_from(&self) -> [Option<Vec3>; 6] {
    self.drawn.map(|drawn| drawn.map(|it| it.position))
  }

  /// The faces this frame lights.
  #[cfg(test)]
  pub(crate) fn count_lit(&self) -> usize {
    self.due.len()
  }

  /// Texels a side a face is drawn at for a cube `size` texels a side.
  pub(crate) fn get_drawn_size(size: u32) -> u32 {
    (size * Self::DRAWN_OVER).min(Self::DRAWN_MOST).max(size)
  }

  /// Draws no face this frame: nothing reads the cube. Its faces and their G-buffers go, since the prefilter fills their
  /// mip with the sky meanwhile.
  pub(crate) fn rest(&mut self) {
    self.due.clear();
    self.band_due = None;
    self.band_slot = None;
    self.offer = None;
    self.is_redrawn = false;
    self.is_completing = false;
    self.is_active = false;
    self.drawn = [None; 6];
    self.redraw = None;
    self.faces = None;
  }

  /// A face's camera from `position`, looking down its axis with the up a cube texture's face lays its texels by.
  fn create_view(face: u32, position: Vec3) -> CameraView {
    let (forward, up): (Vec3, Vec3) = match face {
      0 => (Vec3::X, Vec3::Y),
      1 => (Vec3::NEG_X, Vec3::Y),
      2 => (Vec3::Y, Vec3::NEG_Z),
      3 => (Vec3::NEG_Y, Vec3::Z),
      4 => (Vec3::Z, Vec3::Y),
      _ => (Vec3::NEG_Z, Vec3::Y),
    };
    let look: Mat4 = glam::camera::rh::view::look_at_mat4(position, position + forward, up);

    CameraView::new(position, look, 90.0, 1.0, Self::NEAR, Self::FAR)
  }
}

impl ViewFeature for ReflectionProbeCube {
  /// Forgets that the frame drew its faces: they draw again, and a cube made again band by band starts again.
  fn abandon_frame(&mut self) {
    for FaceDue { face, .. } in self.due.drain(..) {
      self.drawn[face as usize] = None;
    }

    if self.band_due.take().is_some() {
      self.redraw = None;
    }
  }

  /// Forgets every face after a cut, held about where the camera stood: each is drawn whole again from where it
  /// stands, all together and at once, rather than band by band each in its turn. After a cut of the lighting it keeps
  /// them and lights them all again together, rather than each in its turn.
  fn restart(&mut self, restart: ViewRestart) {
    match restart {
      ViewRestart::Motion => {}
      ViewRestart::Cut => self.is_cut = true,
      ViewRestart::Light => self.is_relit = true,
    }
  }
}
