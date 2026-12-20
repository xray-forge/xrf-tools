use std::time::Instant;

use xrf_light_anim::LightAnimFile;
use xrf_ltx::Ltx;
use xrf_material::XrayTextureScope;
use xrf_session::{SessionPart, SessionPartId, SessionSnapshot};
use xrf_vfs::XraySearch;
use xrf_visual::{LightsDescription, LightsPacker};

use crate::level::SelectedLevel;
use crate::parts::{LevelSpawnPart, LevelSpawnVisualsPart, LevelTextureReference, PackedLevelLights};
use crate::report::LevelReport;

/// Change event name of the lights part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_LIGHTS_PART: &str = "lights";

/// Inputs of a level's own and spawned lights: colour animations and projector textures; the renderer holds the lights.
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
  /// Collects the open level's lights, recording their inputs. Without a readable spawn only the level's own lights
  /// remain; without configs zones are unlit and lamps keep their spawn flags.
  pub fn pack(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    sections: Option<&Ltx>,
  ) -> PackedLevelLights {
    current
      .parts
      .record_read::<Self, _>(search, |search| Self::pack_recorded(current, search, sections))
  }

  /// Packs the lights, reading everything through `search`.
  fn pack_recorded(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    sections: Option<&Ltx>,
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

    match LevelSpawnPart::get(current, search) {
      Ok(spawn) => LevelSpawnVisualsPart::with_reader(current, search, |visuals| {
        packer.add_objects(spawn.list_kept(), &mut |name| {
          visuals.get(name).ok().and_then(|it| it.rest.clone())
        });
      }),
      Err(error) => LevelReport::missing_spawned_lights(&current.source, &error),
    }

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
