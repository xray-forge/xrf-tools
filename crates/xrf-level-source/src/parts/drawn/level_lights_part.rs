use std::time::Instant;

use xray_light_anim::LightAnimFile;
use xray_spawn::AlifeObjectInherited;
use xrf_ltx::Ltx;
use xrf_material::XrayTextureScope;
use xrf_session::{SessionPart, SessionPartId, SessionSnapshot};
use xrf_vfs::XraySearch;
use xrf_visual::{LightsDescription, LightsPacker, ObjectLight};

use crate::level::SelectedLevel;
use crate::parts::{LevelSpawnPart, LevelSpawnVisualsPart, LevelTextureReference, PackedLevelLights};
use crate::report::LevelReport;

/// Change event name of the lights part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_LIGHTS_PART: &str = "lights";

/// Inputs of a level's own and spawned lights: colour animations and projector textures. The renderer keeps the lights.
pub struct LevelLightsPart;

impl SessionPart for LevelLightsPart {
  type Value = ();

  const NAME: &'static str = LEVEL_LIGHTS_PART;

  const IS_POOLED: bool = false;

  const DEPENDENCIES: &'static [SessionPartId] = &[
    SessionPartId::of::<LevelSpawnPart>(),
    SessionPartId::of::<LevelSpawnVisualsPart>(),
  ];
}

impl LevelLightsPart {
  /// Packs the open level's lights, recording their inputs.
  ///
  /// `lamps` replace those of the spawn; `None` takes the spawn's. Without a readable spawn only they and the level's
  /// own lights remain. Without configs zones are unlit and lamps keep their spawn flags.
  pub fn pack(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    sections: Option<&Ltx>,
    lamps: Option<&[ObjectLight]>,
  ) -> PackedLevelLights {
    current
      .parts
      .record_read::<Self, _>(search, |search| Self::pack_recorded(current, search, sections, lamps))
  }

  /// Packs the lights from what `search` reads.
  fn pack_recorded(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    sections: Option<&Ltx>,
    lamps: Option<&[ObjectLight]>,
  ) -> PackedLevelLights {
    let started: Instant = Instant::now();
    let animations: Option<LightAnimFile> = search
      .read(LightAnimFile::FILE_NAME)
      .and_then(LightAnimFile::read_from_bytes)
      .inspect_err(|error| LevelReport::unreadable_animations(LightAnimFile::FILE_NAME, error))
      .ok();
    let mut packer: LightsPacker<'_> = LightsPacker::new(animations.as_ref());

    if let Some(sections) = sections {
      packer = packer.with_sections(sections);
    }

    LevelSpawnVisualsPart::with_reader(current, search, |visuals| {
      let mut pose_visual = |name: &str| visuals.get(name).ok().and_then(|it| it.rest.clone());

      for lamp in lamps.into_iter().flatten() {
        packer.add_object_light(lamp, &mut pose_visual);
      }

      match LevelSpawnPart::get(current, search) {
        Ok(spawn) => packer.add_objects(
          spawn.list_kept().filter(|object| {
            lamps.is_none() || !matches!(object.inherited, AlifeObjectInherited::CseAlifeObjectHangingLamp(_))
          }),
          &mut pose_visual,
        ),
        Err(error) => LevelReport::missing_spawned_lights(&current.source, &error),
      }
    });

    if let Some(lights) = current.level.lights.as_ref() {
      packer.add_level_lights(&lights.lights);
    }

    let lights: LightsDescription = packer.pack();
    let scope: XrayTextureScope = current.source.get_texture_scope();

    LevelReport::lights(&current.source, &lights, started);

    PackedLevelLights {
      projectors: lights
        .projectors
        .iter()
        .map(|reference| LevelTextureReference::locate(&scope, search, reference.clone()))
        .collect(),
      lights,
    }
  }
}
