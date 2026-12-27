use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{CameraView, RenderReflectionProbeResolution};
use xrf_renderer_core::BindGroupCache;

use crate::context::gpu_requirements::can_stamp_between_passes;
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

/// The level around the camera as a cube, updated a face or a band a frame and lit into the first mip of the
/// prefiltered sky cube. A reflection that meets nothing on the screen then reads the trees and hills about it. Faces
/// it does not hold, as after a cut, are all drawn whole in one frame.
pub(crate) struct ReflectionProbeCube {
  /// Camera each face is drawn whole and lit by, and the camera of a band.
  face_views: [ViewBinding; 6],
  band_view: ViewBinding,
  /// Slot of the view's shadow culls that this frame's band is culled into, if it draws one.
  band_slot: Option<u32>,
  /// G-buffers of the faces, while the cube is in use.
  faces: Option<ReflectionProbeFaces>,
  /// Faces this frame lights, the face lit last, from which the next turn goes on, and the sun's direction they are lit
  /// by.
  due: Vec<FaceDue>,
  face: u32,
  to_sun: Vec3,
  /// Texels a side of the cube's faces, from the settings.
  size: u32,
  /// Whether this frame's faces are drawn whole before they are lit.
  is_redrawn: bool,
  /// Whether this frame's offer draws every missing face, so the cube holds all six afterwards.
  is_completing: bool,
  /// Band of the redrawn face drawn this frame, set by `commit`.
  band_due: Option<ReflectionProbeBand>,
  /// Whether the prefiltered cube's first mip holds the probe this frame. While the probe rests, the prefilter fills
  /// that mip with the sky.
  is_active: bool,
  /// Record of each face's last draw and light, `None` before it is drawn.
  drawn: [Option<FaceDrawn>; 6],
  /// Face being redrawn band by band into the spare.
  redraw: Option<FaceRedraw>,
  /// Face being relit band by band in place.
  relight: Option<FaceRelight>,
  /// Frames prepared since creation.
  frame: u32,
  /// Most parts of a face a band draws, by `get_band_parts_most`.
  band_parts_most: u32,
  /// Offer of this frame.
  offer: Option<CubeOffer>,
  /// Whether the camera cut since the last offer, which forgets every face.
  is_cut: bool,
  /// Whether the lighting cut since every face was last lit, which relights them all together.
  is_relit: bool,
}

/// Pass names, as the timer reports them, of a whole face's draw, a band of each face, and a face's relight. A band is
/// named by its face so the scheduler learns each face's own cost, which differs widely between the sky and the ground.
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

// A face is lit again within `REFRESH_FRAMES` and one spacing. Its pass's bind groups and views must live longer than
// that, or each relight creates them again.
const _: () = assert!(
  ((ReflectionProbeCube::REFRESH_FRAMES + ReflectionProbeCube::REFRESH_SPACING) as u64)
    < BindGroupCache::MAX_IDLE_FRAMES
);

/// Last draw of a face: the camera's position, the scene's contents and the size; with the sun's direction and the
/// frame of its last light.
#[derive(Clone, Copy)]
struct FaceDrawn {
  position: Vec3,
  contents: usize,
  size: u32,
  to_sun: Vec3,
  lit: u32,
}

/// Face being redrawn band by band: its index, the position it is seen from, the scene's contents at its first band,
/// the parts drawn, and the bands' turn.
#[derive(Clone, Copy)]
struct FaceRedraw {
  face: u32,
  position: Vec3,
  contents: usize,
  parts: u32,
  turn: TimeSliceTurn,
}

/// Face being relit band by band: its index, the sun's direction every band is lit by, and the bands lit, of
/// `ReflectionProbeCube::REFRESH_SPACING`.
#[derive(Clone, Copy)]
struct FaceRelight {
  face: u32,
  to_sun: Vec3,
  step: u32,
}

/// Face this frame lights, and the band of it, with its slot of the view's shadow culls when it is drawn whole first.
#[derive(Clone, Copy)]
struct FaceDue {
  face: u32,
  band: ReflectionProbeBand,
  slot: Option<u32>,
}

/// Work a frame offers: faces to light together, each drawn whole first from `redrawn_at` or, when that is `None`, kept
/// as it was drawn; or the next band of the redrawn face, or of the relit one.
#[derive(Clone, Copy)]
enum CubeOffer {
  Faces {
    ticket: TimeSliceTicket,
    faces: [bool; 6],
    redrawn_at: Option<Vec3>,
  },
  Band,
  Relight(TimeSliceTicket),
}

impl FaceRelight {
  /// Returns the band to light next.
  fn get_band(self) -> ReflectionProbeBand {
    ReflectionProbeBand::of_step(self.step, ReflectionProbeCube::REFRESH_SPACING)
  }

  /// Returns the relight after its next band is lit, `None` once every band is.
  fn advance(self) -> Option<Self> {
    let step: u32 = self.step + 1;

    (step < ReflectionProbeCube::REFRESH_SPACING).then_some(Self { step, ..self })
  }
}

impl ReflectionProbeCube {
  /// Factor of a face's G-buffer size over the cube's, averaged down so a thin tree does not alias out of the probe.
  /// The size is at most `DRAWN_MOST`, which bounds the memory of the G-buffers.
  pub(crate) const DRAWN_OVER: u32 = 2;
  pub(crate) const DRAWN_MOST: u32 = 1024;
  /// Near and far distance of the faces from the camera, in metres: past what stands about it, which the screen traces,
  /// to the whole of a level.
  const NEAR: f32 = 15.0;
  const FAR: f32 = 1200.0;
  /// Metres the camera moves before a face is redrawn; the cosine of the sun's turn that relights it; and the frames
  /// after which it is relit anyway, for the weather's light.
  const MOVED: f32 = 1.0;
  const SUN_TURNED: f32 = 0.9994;
  const REFRESH_FRAMES: u32 = 30;
  /// Frames a face is relit over, a band each, which spreads the six evenly over `REFRESH_FRAMES`. A face relit in one
  /// frame made that frame the slowest of every few.
  const REFRESH_SPACING: u32 = Self::REFRESH_FRAMES / 6;
  /// Fewest of a face's `ReflectionProbeBand::PARTS` that a band past its wait draws (a quarter of the face), and the
  /// most frames a band waits.
  const PARTS_LEAST: u32 = 4;
  const BAND_WAIT_MOST: u32 = 2;
  /// Most parts a band draws where its cost cannot be timed.
  const PARTS_MOST_UNTIMED: u32 = 2;
  /// Milliseconds per texel of a drawn face, and per relit face, before the timer measures one.
  const DRAW_SEED: f32 = 1.1e-6;
  const LIGHT_SEED: f32 = 0.01;

  /// Returns the most parts of a face a band draws on a device with `features`.
  ///
  /// The budget alone limits a band whose cost is timed. Elsewhere the budget goes by a guess far from the GPU's own
  /// cost, and would draw most of a face in one long frame.
  pub(crate) fn get_band_parts_most(features: wgpu::Features) -> u32 {
    if can_stamp_between_passes(features) {
      ReflectionProbeBand::PARTS
    } else {
      Self::PARTS_MOST_UNTIMED
    }
  }

  pub(crate) fn new(device: &wgpu::Device, view_layout: &wgpu::BindGroupLayout) -> Self {
    Self {
      face_views: std::array::from_fn(|_| ViewBinding::new(device, view_layout)),
      band_parts_most: Self::get_band_parts_most(device.features()),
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
      relight: None,
      frame: 0,
      offer: None,
      is_cut: false,
      is_relit: false,
    }
  }

  /// Takes over the faces' G-buffers of `last`; every face counts as not drawn yet.
  pub(crate) fn reuse_resources(&mut self, last: Self) {
    self.faces = last.faces;
  }

  /// Returns whether the prefiltered cube's first mip holds the probe this frame.
  pub(crate) fn is_active(&self) -> bool {
    self.is_active
  }

  /// Returns whether this frame's offer draws every missing face, so the sky's refill can blur the whole cube from them
  /// in the same frame (`SkyRefill::offer`).
  pub(crate) fn is_completing(&self) -> bool {
    self.is_completing
  }

  /// Returns the position each face was last drawn from, `None` for a missing face.
  #[cfg(test)]
  pub(crate) fn list_drawn_from(&self) -> [Option<Vec3>; 6] {
    self.drawn.map(|drawn| drawn.map(|it| it.position))
  }

  /// Returns the number of faces this frame lights.
  #[cfg(test)]
  pub(crate) fn count_lit(&self) -> usize {
    self.due.len()
  }

  /// Lists the band this frame lights of each face.
  #[cfg(test)]
  pub(crate) fn list_lit(&self) -> [Option<ReflectionProbeBand>; 6] {
    std::array::from_fn(|face| {
      self
        .due
        .iter()
        .find(|due| due.face as usize == face)
        .map(|due| due.band)
    })
  }

  /// Returns the texels a side a face is drawn at for a cube `size` texels a side.
  pub(crate) fn get_drawn_size(size: u32) -> u32 {
    (size * Self::DRAWN_OVER).min(Self::DRAWN_MOST).max(size)
  }

  /// Draws nothing this frame because nothing reads the cube. Drops the faces and their G-buffers, since the prefilter
  /// fills their mip with the sky meanwhile.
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
    self.relight = None;
    self.faces = None;
  }

  /// Returns a face's camera at `position`, looking down its axis with the up direction of a cube texture's face.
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
  /// Discards the frame's draws: its faces draw again, and a band by band redraw starts over.
  fn abandon_frame(&mut self) {
    self.relight = None;

    for FaceDue { face, .. } in self.due.drain(..) {
      self.drawn[face as usize] = None;
    }

    if self.band_due.take().is_some() {
      self.redraw = None;
    }
  }

  /// Forgets every face after a camera cut, so all are drawn whole again at once. After a lighting cut it keeps them
  /// and relights them all together.
  fn restart(&mut self, restart: ViewRestart) {
    match restart {
      ViewRestart::Motion => {}
      ViewRestart::Cut => self.is_cut = true,
      ViewRestart::Light => self.is_relit = true,
    }
  }
}
