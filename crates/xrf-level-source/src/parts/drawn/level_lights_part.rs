use std::sync::Arc;
use std::time::Instant;

use xray_light_anim::LightAnimFile;
use xray_spawn::AlifeObjectInherited;
use xrf_collections::BTreeSet;
use xrf_ltx::Ltx;
use xrf_material_xray_import::XrayTextureScope;
use xrf_session::{SessionPart, SessionPartId, SessionSnapshot};
use xrf_vfs::XraySearch;
use xrf_visual::{LightDescription, LightsPacker, ObjectLight, VisualRestPose};

use crate::level::SelectedLevel;
use crate::parts::{
  LevelSpawnPart, LevelSpawnVisualsPart, LevelTextureReference, PackedLevelLights, PackedObjectLights,
};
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
  /// `has_lamps` takes the lamps of the spawn. Without a readable spawn only the level's own lights remain. Without
  /// configs zones are unlit and lamps keep their spawn flags.
  pub fn pack(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    sections: Option<&Ltx>,
    has_lamps: bool,
  ) -> PackedLevelLights {
    current.parts.record_read::<Self, _>(search, |search| {
      Self::pack_recorded(current, search, sections, has_lamps)
    })
  }

  /// Packs the lights that objects give, each with the name of the object's visual, recording their inputs.
  ///
  /// A light whose visual cannot be read is at its object's own place.
  pub fn pack_object_lights<'a>(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    lights: impl IntoIterator<Item = (&'a ObjectLight, Option<&'a str>)>,
  ) -> PackedObjectLights {
    current.parts.record_read::<Self, _>(search, |search| {
      let animations: Option<LightAnimFile> = Self::read_animations(search);
      let mut packer: LightsPacker<'_> = LightsPacker::new(animations.as_ref());
      let lights: Vec<Vec<LightDescription>> = LevelSpawnVisualsPart::with_reader(current, search, |visuals| {
        lights
          .into_iter()
          .map(|(light, visual)| {
            let pose: Option<Arc<VisualRestPose>> =
              visual.and_then(|name| visuals.get(name).ok().and_then(|it| it.rest.clone()));

            packer.describe_own_light(light, pose.as_deref())
          })
          .collect()
      });

      PackedObjectLights {
        projectors: Self::locate_projectors(current, search, lights.iter().flatten()),
        lights,
      }
    })
  }

  /// Reads the colour animations; `None` when they do not read, so that no light animates.
  fn read_animations(search: &XraySearch) -> Option<LightAnimFile> {
    search
      .read(LightAnimFile::FILE_NAME)
      .and_then(LightAnimFile::read_from_bytes)
      .inspect_err(|error| LevelReport::unreadable_animations(LightAnimFile::FILE_NAME, error))
      .ok()
  }

  /// Locates each projector of `lights` once.
  fn locate_projectors<'a>(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    lights: impl IntoIterator<Item = &'a LightDescription>,
  ) -> Vec<LevelTextureReference> {
    let scope: XrayTextureScope = current.source.get_texture_scope();

    lights
      .into_iter()
      .filter_map(|light| light.projector.as_deref())
      .collect::<BTreeSet<&str>>()
      .into_iter()
      .map(|reference| LevelTextureReference::locate(&scope, search, String::from(reference)))
      .collect()
  }

  /// Packs the lights from what `search` reads.
  fn pack_recorded(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    sections: Option<&Ltx>,
    has_lamps: bool,
  ) -> PackedLevelLights {
    let started: Instant = Instant::now();
    let animations: Option<LightAnimFile> = Self::read_animations(search);
    let mut packer: LightsPacker<'_> = LightsPacker::new(animations.as_ref());

    if let Some(sections) = sections {
      packer = packer.with_sections(sections);
    }

    LevelSpawnVisualsPart::with_reader(current, search, |visuals| match LevelSpawnPart::get(current, search) {
      Ok(spawn) => packer.add_objects(
        spawn.list_kept().filter(|object| {
          has_lamps || !matches!(object.inherited, AlifeObjectInherited::CseAlifeObjectHangingLamp(_))
        }),
        &mut |name| visuals.get(name).ok().and_then(|it| it.rest.clone()),
      ),
      Err(error) => LevelReport::missing_spawned_lights(&current.source, &error),
    });

    if let Some(lights) = current.level.lights.as_ref() {
      packer.add_level_lights(&lights.lights);
    }

    let lights: Vec<LightDescription> = packer.pack();

    LevelReport::lights(&current.source, &lights, started);

    PackedLevelLights {
      projectors: Self::locate_projectors(current, search, &lights),
      lights,
    }
  }
}
