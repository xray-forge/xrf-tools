use xray_gamemtl::GameMtlFile;
use xray_level::{LevelDetailsFile, LevelFile};
use xray_light_anim::LightAnimFile;
use xray_particles::ParticlesFile;
use xray_shaders::ShaderCompilerFile;
use xray_sound::SoundEnvironmentFile;
use xrf_archive::ArchiveReadPolicy;
use xrf_error::XrfResult;
use xrf_extension::{XrayExtension, XrayExtensionOf};
use xrf_vfs::{XrayAssetType, XrayLogicalPath};

use crate::describe::anm::ArchiveAnmDescription;
use crate::describe::description::{ArchiveDescribeError, ArchiveFileDescription, ArchiveFormatDescription};
use crate::describe::detail::{ArchiveDetailLibraryDescription, ArchiveDetailModel};
use crate::describe::efd::ArchiveEfdDescription;
use crate::describe::gamemtl::ArchiveGameMtlDescription;
use crate::describe::level::{
  ArchiveLevelAiDescription, ArchiveLevelCollisionDescription, ArchiveLevelDescription, ArchiveLevelEnvModDescription,
  ArchiveLevelFogVolDescription, ArchiveLevelGameDescription, ArchiveLevelGeomDescription, ArchiveLevelHomDescription,
  ArchiveLevelLightsDescription, ArchiveLevelPsStaticDescription, ArchiveLevelSndStaticDescription,
  ArchiveLevelSomDescription, ArchiveLevelWallmarksDescription,
};
use crate::describe::light_anim::ArchiveLightAnimDescription;
use crate::describe::omf::ArchiveOmfDescription;
use crate::describe::particles::ArchiveParticlesDescription;
use crate::describe::ppe::ArchivePpeDescription;
use crate::describe::shader_compiler::ArchiveShaderCompilerDescription;
use crate::describe::shaders::ArchiveShadersDescription;
use crate::describe::sound::ArchiveSoundEnvironmentDescription;
use crate::describe::source::{ArchiveDescribeSource, ArchiveEntryReader};
use crate::describe::spawn::{ArchiveLevelSpawnDescription, ArchiveSpawnDescription};
use crate::describe::thm::ArchiveThmDescription;

/// Format of an entry, which decides its describer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArchiveDescribedFormat {
  /// Object motion, `.anm` and `.anm1`, two extensions of one format.
  Anm,
  /// Standalone detail object, `.dm`.
  Detail,
  /// Detail layer of a level, `level.details`.
  DetailLibrary,
  /// Trained evaluation function, `.efd`.
  Efd,
  /// Local weather overrides of a level, `level.env_mod`.
  LevelEnvMod,
  /// Volumetric fog of a level, `level.fog_vol`.
  LevelFogVol,
  /// Respawn points and patrol paths of a level, `level.game`.
  LevelGame,
  /// Game material library, `gamemtl.xr`.
  GameMtl,
  /// Occlusion mesh of a level, `level.hom`.
  LevelHom,
  /// Render geometry of a level, `level.geom`.
  LevelGeom,
  /// Distant render geometry of a level, `level.geomX`, in the format of `level.geom`.
  LevelGeomDetail,
  /// Colour animation library, `lanims.xr`.
  LightAnim,
  /// Compiler shader library, `shaders_xrlc.xr`.
  ShaderCompiler,
  /// Sound environment library, `senvironment.xr`.
  SoundEnvironment,
  /// Compiled lights of a level, `build.lights`.
  LevelLights,
  /// Particle effects placed on a level, `level.ps_static`.
  LevelPsStatic,
  /// Sounds placed on a level, `level.snd_static`.
  LevelSndStatic,
  /// Sound occlusion mesh of a level, `level.som`.
  LevelSom,
  /// Baked decals of a level, `level.wallmarks`.
  LevelWallmarks,
  /// Navigation grid of a level, `level.ai`.
  LevelAi,
  /// Collision mesh of a level, `level.cform`.
  LevelCollision,
  /// Compiled level bundle, `level`.
  Level,
  /// Motion bank, `.omf`: the partition and motions of `CKinematicsAnimated`.
  Omf,
  /// Particle library, `particles.xr`.
  Particles,
  /// Post-process effect, `.ppe`.
  Ppe,
  /// Compiled blender library, `shaders.xr`.
  Shaders,
  /// Game spawn or a level's object list, both `.spawn`. The name does not tell them apart, so the describer looks for
  /// the header of a game spawn.
  Spawn,
  /// Texture descriptor, `.thm`: `ETextureThumbnail` with its `STextureParams`.
  Thm,
}

impl ArchiveDescribedFormat {
  /// Returns the format of an entry by its name, or `None` when it has no describer.
  pub(crate) fn of(name: &str) -> Option<Self> {
    match XrayExtensionOf::of(name).known() {
      Some(XrayExtension::Anm | XrayExtension::Anm1) => Some(Self::Anm),
      Some(XrayExtension::EnvMod) => Some(Self::LevelEnvMod),
      Some(XrayExtension::FogVol) => Some(Self::LevelFogVol),
      Some(XrayExtension::Game) => Some(Self::LevelGame),
      Some(XrayExtension::Geom) => Some(Self::LevelGeom),
      Some(XrayExtension::GeomX) => Some(Self::LevelGeomDetail),
      Some(XrayExtension::Hom) => Some(Self::LevelHom),
      Some(XrayExtension::Lights) => Some(Self::LevelLights),
      Some(XrayExtension::PsStatic) => Some(Self::LevelPsStatic),
      Some(XrayExtension::SndStatic) => Some(Self::LevelSndStatic),
      Some(XrayExtension::Som) => Some(Self::LevelSom),
      Some(XrayExtension::Wallmarks) => Some(Self::LevelWallmarks),
      Some(XrayExtension::Efd) => Some(Self::Efd),
      Some(XrayExtension::Ai) => Some(Self::LevelAi),
      Some(XrayExtension::CForm) => Some(Self::LevelCollision),
      Some(XrayExtension::Dm) => Some(Self::Detail),
      Some(XrayExtension::Omf) => Some(Self::Omf),
      Some(XrayExtension::Ppe) => Some(Self::Ppe),
      Some(XrayExtension::Spawn) => Some(Self::Spawn),
      Some(XrayExtension::Thm) => Some(Self::Thm),
      // These names do not state a format, so the whole file name decides. `.details` is among them because vanilla
      // also ships a compiler intermediate with that extension.
      Some(XrayExtension::Details | XrayExtension::Xr) | None => Self::of_named(name),
      Some(_) => None,
    }
  }

  /// Returns whether the format's describer seeks through the entry instead of holding it, so that no size limit
  /// applies.
  pub(crate) const fn reads_by_seeking(self) -> bool {
    matches!(
      self,
      Self::Spawn | Self::LevelAi | Self::LevelCollision | Self::LevelGeom | Self::LevelGeomDetail
    )
  }

  /// Reads and describes an entry of this format, or returns `None` when the entry turns out to be another one.
  ///
  /// `policy` limits the parts a describer reads whole.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not of this format.
  pub(crate) fn describe(
    self,
    source: &ArchiveDescribeSource<'_>,
    name: &str,
    policy: &ArchiveReadPolicy,
  ) -> XrfResult<Option<ArchiveFormatDescription>> {
    Ok(Some(match self {
      Self::Anm => ArchiveAnmDescription::read(source, name)?.into(),
      Self::Detail => ArchiveDetailModel::read(source, name)?.into(),
      Self::DetailLibrary => ArchiveDetailLibraryDescription::read(source, name)?.into(),
      Self::LevelEnvMod => ArchiveLevelEnvModDescription::read(source, name)?.into(),
      Self::LevelFogVol => ArchiveLevelFogVolDescription::read(source, name)?.into(),
      Self::LevelGame => ArchiveLevelGameDescription::read(source, name)?.into(),
      Self::GameMtl => ArchiveGameMtlDescription::read(source, name)?.into(),
      Self::LevelHom => ArchiveLevelHomDescription::read(source, name)?.into(),
      Self::LevelGeom => ArchiveLevelGeomDescription::read(source, name, false)?.into(),
      Self::LevelGeomDetail => ArchiveLevelGeomDescription::read(source, name, true)?.into(),
      Self::LightAnim => ArchiveLightAnimDescription::read(source, name)?.into(),
      Self::ShaderCompiler => ArchiveShaderCompilerDescription::read(source, name)?.into(),
      Self::SoundEnvironment => ArchiveSoundEnvironmentDescription::read(source, name)?.into(),
      Self::LevelLights => ArchiveLevelLightsDescription::read(source, name)?.into(),
      Self::LevelPsStatic => ArchiveLevelPsStaticDescription::read(source, name)?.into(),
      Self::LevelSndStatic => ArchiveLevelSndStaticDescription::read(source, name)?.into(),
      Self::LevelSom => ArchiveLevelSomDescription::read(source, name)?.into(),
      Self::LevelWallmarks => ArchiveLevelWallmarksDescription::read(source, name)?.into(),
      Self::Efd => ArchiveEfdDescription::read(source, name)?.into(),
      Self::LevelAi => ArchiveLevelAiDescription::read(source, name)?.into(),
      Self::LevelCollision => ArchiveLevelCollisionDescription::read(source, name)?.into(),
      Self::Level => ArchiveLevelDescription::read(source, name)?.into(),
      Self::Omf => ArchiveOmfDescription::read(source, name)?.into(),
      Self::Particles => ArchiveParticlesDescription::read(source, name)?.into(),
      Self::Ppe => ArchivePpeDescription::read(source, name)?.into(),
      Self::Shaders => ArchiveShadersDescription::read(source, name)?.into(),
      Self::Spawn => return Self::describe_spawn(source, name, policy),
      Self::Thm => ArchiveThmDescription::read(source, name)?.into(),
    }))
  }

  /// Describes a `.spawn` as a game spawn when it has a header, else as a level's object list, else by its chunk tree.
  ///
  /// The entry is opened once, because a volume returns it whole each time. An object list is read whole, so the size
  /// limit applies to it: a damaged game spawn must not be parsed as a list.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read.
  fn describe_spawn(
    source: &ArchiveDescribeSource<'_>,
    name: &str,
    policy: &ArchiveReadPolicy,
  ) -> XrfResult<Option<ArchiveFormatDescription>> {
    let mut entry: ArchiveEntryReader = source.open_entry(name)?;

    if let Some(set) = ArchiveSpawnDescription::of_entry(&mut entry) {
      return Ok(Some(set.into()));
    }

    let size: u64 = entry.size();

    if !policy.allows_describe_read(size) {
      return Ok(Some(ArchiveFormatDescription::refuse(ArchiveDescribeError::TooLarge {
        size,
        maximum: policy.maximum_describe_size,
      })));
    }

    Ok(Some(match ArchiveLevelSpawnDescription::of_entry(&mut entry) {
      Some(list) => list.into(),
      None => ArchiveFileDescription::describe_container_of(&mut entry, name, policy),
    }))
  }

  /// Returns the format of a file the engine loads by its full name.
  ///
  /// Six unrelated libraries share `.xr`, `level` has no extension, and `.details` is also the extension of a compiler
  /// intermediate. [`XrayLogicalPath`] applies the same case and separator rules as the name table.
  fn of_named(name: &str) -> Option<Self> {
    let path: XrayLogicalPath = XrayLogicalPath::new(name).ok()?;

    match path.file_name() {
      GameMtlFile::FILE_NAME => Some(Self::GameMtl),
      LightAnimFile::FILE_NAME => Some(Self::LightAnim),
      LevelFile::FILE_NAME => Some(Self::Level),
      LevelDetailsFile::FILE_NAME => Some(Self::DetailLibrary),
      ParticlesFile::FILE_NAME => Some(Self::Particles),
      SoundEnvironmentFile::FILE_NAME => Some(Self::SoundEnvironment),
      XrayAssetType::SHADER_LIBRARY_PATH => Some(Self::Shaders),
      ShaderCompilerFile::FILE_NAME => Some(Self::ShaderCompiler),
      _ => None,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::ArchiveDescribedFormat;

  #[test]
  fn a_descriptor_is_claimed_however_its_extension_is_spelled() {
    assert_eq!(
      ArchiveDescribedFormat::of("textures\\act\\act_arm_1.thm"),
      Some(ArchiveDescribedFormat::Thm)
    );
    assert_eq!(
      ArchiveDescribedFormat::of("textures\\act\\act_arm_1.THM"),
      Some(ArchiveDescribedFormat::Thm)
    );
  }

  #[test]
  fn a_motion_bank_is_claimed_however_its_extension_is_spelled() {
    assert_eq!(
      ArchiveDescribedFormat::of("meshes\\actors\\stalker_animation.omf"),
      Some(ArchiveDescribedFormat::Omf)
    );
    assert_eq!(
      ArchiveDescribedFormat::of("meshes\\actors\\stalker_animation.OMF"),
      Some(ArchiveDescribedFormat::Omf)
    );
  }

  #[test]
  fn an_object_motion_is_claimed_under_either_spelling_of_its_extension() {
    for name in [
      "anims\\camera_effects\\head_shot.anm",
      "anims\\camera_effects\\head_shot.ANM",
      "anims\\dof_zoom_in.anm1",
    ] {
      assert_eq!(
        ArchiveDescribedFormat::of(name),
        Some(ArchiveDescribedFormat::Anm),
        "'{name}' is an object motion"
      );
    }
  }

  #[test]
  fn a_post_process_effect_is_claimed_by_its_extension() {
    assert_eq!(
      ArchiveDescribedFormat::of("anims\\camera_effects\\acidic.ppe"),
      Some(ArchiveDescribedFormat::Ppe)
    );
    assert_eq!(
      ArchiveDescribedFormat::of("anims\\BLINK.PPE"),
      Some(ArchiveDescribedFormat::Ppe)
    );
  }

  #[test]
  fn a_detail_layer_is_claimed_by_its_name_and_a_detail_object_by_its_extension() {
    assert_eq!(
      ArchiveDescribedFormat::of("levels\\l01_escape\\level.details"),
      Some(ArchiveDescribedFormat::DetailLibrary)
    );
    assert_eq!(
      ArchiveDescribedFormat::of("meshes\\dm\\rain.dm"),
      Some(ArchiveDescribedFormat::Detail)
    );
  }

  #[test]
  fn a_file_that_only_shares_the_detail_extension_is_left_to_the_container_walk() {
    // Vanilla ships `recalculation_data_slots.details` beside a real one, in another format: its first chunk has 4
    // bytes, where a library has a 24-byte header.
    assert_eq!(
      ArchiveDescribedFormat::of("levels\\mp_pripyat\\recalculation_data_slots.details"),
      None
    );
  }

  #[test]
  fn every_level_companion_is_claimed_by_its_extension() {
    for (name, expected) in [
      ("levels\\l01_escape\\level.hom", ArchiveDescribedFormat::LevelHom),
      ("levels\\l01_escape\\level.som", ArchiveDescribedFormat::LevelSom),
      ("levels\\l01_escape\\level.env_mod", ArchiveDescribedFormat::LevelEnvMod),
      ("levels\\l01_escape\\level.fog_vol", ArchiveDescribedFormat::LevelFogVol),
      (
        "levels\\l01_escape\\level.ps_static",
        ArchiveDescribedFormat::LevelPsStatic,
      ),
      (
        "levels\\l01_escape\\level.snd_static",
        ArchiveDescribedFormat::LevelSndStatic,
      ),
      ("levels\\l01_escape\\level.game", ArchiveDescribedFormat::LevelGame),
      (
        "levels\\l01_escape\\level.wallmarks",
        ArchiveDescribedFormat::LevelWallmarks,
      ),
    ] {
      assert_eq!(
        ArchiveDescribedFormat::of(name),
        Some(expected),
        "'{name}' is a level companion"
      );
    }
  }

  #[test]
  fn a_companion_the_compiler_names_for_itself_is_still_claimed() {
    // The light list is `build.lights`, not `level.lights`, and the two atmosphere files also ship disabled under
    // another stem, so the extension decides all three.
    assert_eq!(
      ArchiveDescribedFormat::of("levels\\l01_escape\\build.lights"),
      Some(ArchiveDescribedFormat::LevelLights)
    );
    assert_eq!(
      ArchiveDescribedFormat::of("levels\\l01_escape\\_disabled_level.env_mod"),
      Some(ArchiveDescribedFormat::LevelEnvMod)
    );
    assert_eq!(
      ArchiveDescribedFormat::of("levels\\l01_escape\\_disabled_level.fog_vol"),
      Some(ArchiveDescribedFormat::LevelFogVol)
    );
  }

  #[test]
  fn an_evaluation_function_is_claimed_wherever_it_sits() {
    // These files share no stem: each is named after the value it evaluates.
    assert_eq!(
      ArchiveDescribedFormat::of("common\\WeaponEffectiveness.efd"),
      Some(ArchiveDescribedFormat::Efd)
    );
    assert_eq!(
      ArchiveDescribedFormat::of("common\\birthpercentage.EFD"),
      Some(ArchiveDescribedFormat::Efd)
    );
  }

  #[test]
  fn a_library_is_claimed_by_its_stem_rather_than_by_its_extension() {
    assert_eq!(
      ArchiveDescribedFormat::of("shaders.xr"),
      Some(ArchiveDescribedFormat::Shaders)
    );
    assert_eq!(
      ArchiveDescribedFormat::of("Particles.XR"),
      Some(ArchiveDescribedFormat::Particles)
    );
  }

  #[test]
  fn a_library_is_claimed_wherever_it_sits() {
    // The libraries ship at the root of a tree, but an archive may hold one deeper.
    assert_eq!(
      ArchiveDescribedFormat::of("mod\\overrides/Shaders.xr"),
      Some(ArchiveDescribedFormat::Shaders)
    );
  }

  #[test]
  fn a_library_no_name_claims_stays_unclaimed_though_it_shares_the_extension() {
    // The extension `.xr` alone decides nothing, so an unknown library is not read as another one.
    for name in ["unknown.xr", "shaders_xrlc_backup.xr", "gamemtl2.xr"] {
      assert_eq!(ArchiveDescribedFormat::of(name), None, "'{name}' has no describer yet");
    }
  }

  #[test]
  fn a_stem_that_only_ends_in_a_library_name_is_not_one() {
    for name in ["my_shaders.xr", "shaders_backup.xr", "particles2.xr"] {
      assert_eq!(ArchiveDescribedFormat::of(name), None, "'{name}' is not a library");
    }
  }

  #[test]
  fn a_bundle_is_claimed_though_its_name_carries_no_extension() {
    assert_eq!(
      ArchiveDescribedFormat::of("levels\\l01_escape\\level"),
      Some(ArchiveDescribedFormat::Level)
    );
    assert_eq!(
      ArchiveDescribedFormat::of("Levels/L01_Escape/LEVEL"),
      Some(ArchiveDescribedFormat::Level)
    );
  }

  #[test]
  fn a_name_that_only_begins_with_a_named_file_is_not_one() {
    // `level.ai` is another format than the bundle, which is the file named exactly `level`.
    assert_eq!(
      ArchiveDescribedFormat::of("levels\\l01_escape\\level.ai"),
      Some(ArchiveDescribedFormat::LevelAi)
    );

    for name in ["levels\\l01_escape\\level_lods", "mylevel", "levelx"] {
      assert_eq!(ArchiveDescribedFormat::of(name), None, "'{name}' is not a bundle");
    }
  }

  #[test]
  fn render_geometry_and_its_detail_twin_are_told_apart_by_their_extensions() {
    // One reader serves both, but the description says which it read: `level.geomX` holds the distant geometry and no
    // progressive meshes.
    assert_eq!(
      ArchiveDescribedFormat::of("levels\\l01_escape\\level.geom"),
      Some(ArchiveDescribedFormat::LevelGeom)
    );

    for name in ["levels\\l01_escape\\level.geomx", "levels\\l01_escape\\level.geomX"] {
      assert_eq!(
        ArchiveDescribedFormat::of(name),
        Some(ArchiveDescribedFormat::LevelGeomDetail),
        "'{name}' is detail geometry"
      );
    }
  }

  #[test]
  fn render_geometry_is_read_by_seeking_rather_than_held() {
    // A `level.geom` can be 143 MB, so a size limit would refuse most of them.
    for format in [
      ArchiveDescribedFormat::LevelGeom,
      ArchiveDescribedFormat::LevelGeomDetail,
    ] {
      assert!(format.reads_by_seeking(), "{format:?} is too large to hold whole");
    }
  }

  #[test]
  fn every_xr_library_is_claimed_by_its_own_name() {
    // Each `.xr` library is recognized by its full file name.
    for (name, expected) in [
      ("gamemtl.xr", ArchiveDescribedFormat::GameMtl),
      ("lanims.xr", ArchiveDescribedFormat::LightAnim),
      ("particles.xr", ArchiveDescribedFormat::Particles),
      ("senvironment.xr", ArchiveDescribedFormat::SoundEnvironment),
      ("shaders.xr", ArchiveDescribedFormat::Shaders),
      ("shaders_xrlc.xr", ArchiveDescribedFormat::ShaderCompiler),
    ] {
      assert_eq!(
        ArchiveDescribedFormat::of(name),
        Some(expected),
        "'{name}' is a library"
      );
    }
  }

  #[test]
  fn the_two_shader_libraries_are_not_the_same_format() {
    // `shaders.xr` holds the renderer's blenders and `shaders_xrlc.xr` the compiler's shaders. They share shader names
    // only, and the second is not a chunk tree.
    assert_ne!(
      ArchiveDescribedFormat::of("shaders.xr"),
      ArchiveDescribedFormat::of("shaders_xrlc.xr")
    );
  }

  #[test]
  fn everything_without_a_describer_is_left_unclaimed() {
    for name in ["meshes\\actor.ogf", "textures\\act\\act_arm_1.dds", "menu\\intro.ogm"] {
      assert_eq!(ArchiveDescribedFormat::of(name), None, "'{name}' has no describer yet");
    }
  }
}
