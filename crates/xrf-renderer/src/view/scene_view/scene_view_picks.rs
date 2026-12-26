use xrf_error::XrfResult;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::RenderLevelHit;

use crate::scene::level::level_scene::LevelScene;
use crate::scene::static_scene::draw::slot::static_slot_info::StaticSlotInfo;
use crate::scene::static_scene::draw::static_impostor_pick::StaticImpostorPick;
use crate::scene::static_scene::draw::static_pick::StaticPick;
use crate::view::scene_view::SceneView;

/// Kinds of hit in a pick's texel: a cluster by index and place, an impostor by index, or a helper's wire by its
/// helper's id (`PICKED_HELPER` in `frame/helper_pick`).
const PICKED_CLUSTER: u32 = 1;
const PICKED_IMPOSTOR: u32 = 2;
const PICKED_HELPER: u32 = 3;

impl SceneView {
  /// Requests the readback of a pick's texel, once its frame is submitted.
  pub(crate) fn request_pick(&self, slot: usize) {
    self.features.pick.request(slot);
  }

  /// Returns a pick's texel once it is read back; a view created after the pick has no readback and returns a miss.
  pub(crate) fn take_pick(&self, slot: usize) -> Option<XrfResult<[u32; 4]>> {
    self.features.pick.take(slot)
  }

  /// Resolves a pick's texel to what it hit; `unproject` turns its stored depth into the hit position and its distance
  /// along the view, in metres.
  pub(crate) fn resolve_pick(
    &self,
    scene: &LevelScene,
    [kind, cluster, place, stored]: [u32; 4],
    unproject: impl Fn(f32) -> (Vec3, f32),
  ) -> Option<RenderLevelHit> {
    let (point, depth): (Vec3, f32) = unproject(f32::from_bits(stored));
    let point: [f32; 3] = point.to_array();

    match kind {
      PICKED_CLUSTER => {}
      PICKED_HELPER => {
        return scene.helpers.find(cluster).map(|object| RenderLevelHit::Helper {
          object: object.id,
          point,
          depth,
        });
      }
      PICKED_IMPOSTOR => {
        return scene
          .statics
          .resolve_impostor_pick(cluster)
          .map(|StaticImpostorPick { sector, shader_id }| RenderLevelHit::Surface {
            sector,
            shader_id: u32::from(shader_id),
            mesh: None,
            place: None,
            is_impostor: true,
            point,
            depth,
          });
      }
      _ => return None,
    }

    let StaticPick { info, instance }: StaticPick = scene.statics.resolve_pick(cluster, place)?;

    if info.sector == StaticSlotInfo::NO_SECTOR {
      return scene
        .statics
        .resolve_spawn_pick(place)
        .map(|object| RenderLevelHit::Spawn { object, point, depth });
    }

    Some(RenderLevelHit::Surface {
      sector: info.sector,
      shader_id: u32::from(info.shader_id),
      mesh: info.mesh,
      place: instance,
      is_impostor: false,
      point,
      depth,
    })
  }
}
