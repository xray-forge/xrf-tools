use serde::{Deserialize, Serialize};
use xrf_extension::{XrayExtension, XrayExtensionOf};

use crate::asset::XrayAssetRules;

/// Asset kind inferred from the extension or recognized suffix of a logical path.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum XrayAssetType {
  Ai,
  Anm,
  CForm,
  Dds,
  Dm,
  Efd,
  EnvMod,
  FogVol,
  Game,
  Geom,
  GeomX,
  Hom,
  Ini,
  Level,
  Lights,
  Ltx,
  Misc,
  Ogf,
  Ogg,
  Ogm,
  Omf,
  Ppe,
  PsStatic,
  SndStatic,
  Som,
  Script,
  Seq,
  Shader,
  Spawn,
  Thm,
  Wallmarks,
  Details,
  XrPack,
}

impl XrayAssetType {
  /// Logical path of the X-Ray shader library.
  pub const SHADER_LIBRARY_PATH: &'static str = "shaders.xr";

  /// Converts a sound reference into the name the engine registers it under: lower case, without `sounds\` and `.ogg`.
  pub fn sound_reference_name(reference: &str) -> String {
    let reference: String = reference.trim().replace('/', "\\").to_ascii_lowercase();
    let reference: &str = reference.strip_prefix("sounds\\").unwrap_or(&reference);

    if !XrayExtension::Ogg.matches(reference) {
      return reference.to_string();
    }

    // The extension matched, so the last dot is in the file name, not in a directory name.
    reference
      .rsplit_once('.')
      .map_or(reference, |(stem, _)| stem)
      .to_string()
  }

  /// Returns the home directory and extensions of this kind, or `None` when it has no single home.
  pub fn get_rules(self) -> Option<XrayAssetRules> {
    let (directory, extension, authoring_extensions): (&str, XrayExtension, &[XrayExtension]) = match self {
      Self::Ogf => ("meshes", XrayExtension::Ogf, &[]),
      Self::Omf => ("meshes", XrayExtension::Omf, &[]),
      // A reference may name the authored source; the engine loads the compiled `.dds` beside it.
      Self::Dds => (
        "textures",
        XrayExtension::Dds,
        &[XrayExtension::Tga, XrayExtension::Bmp, XrayExtension::Ogm],
      ),
      Self::Thm => ("textures", XrayExtension::Thm, &[]),
      // Frame list of an animated texture. The engine strips the image extension from the texture's reference
      // (`fix_texture_name`) and reads `.seq` alone, never the disabled `.seq_`.
      Self::Seq => (
        "textures",
        XrayExtension::Seq,
        &[
          XrayExtension::Tga,
          XrayExtension::Dds,
          XrayExtension::Bmp,
          XrayExtension::Ogm,
        ],
      ),
      Self::Ogg => ("sounds", XrayExtension::Ogg, &[]),
      Self::Ltx => ("configs", XrayExtension::Ltx, &[]),
      Self::Script => ("scripts", XrayExtension::Script, &[]),
      Self::Ppe => ("anims", XrayExtension::Ppe, &[]),
      _ => return None,
    };

    Some(XrayAssetRules {
      directory,
      extension,
      authoring_extensions,
    })
  }

  /// Returns the kind an extension names, or `None` when it is not a modelled asset.
  pub fn of(extension: XrayExtension) -> Option<Self> {
    Some(match extension {
      XrayExtension::Ai => Self::Ai,
      // Two extensions of one animation container, loaded the same way.
      XrayExtension::Anm | XrayExtension::Anm1 => Self::Anm,
      XrayExtension::CForm => Self::CForm,
      XrayExtension::Dds => Self::Dds,
      XrayExtension::Details => Self::Details,
      XrayExtension::Dm => Self::Dm,
      XrayExtension::Efd => Self::Efd,
      XrayExtension::EnvMod => Self::EnvMod,
      XrayExtension::FogVol => Self::FogVol,
      XrayExtension::Game => Self::Game,
      XrayExtension::Geom => Self::Geom,
      XrayExtension::GeomX => Self::GeomX,
      XrayExtension::Hom => Self::Hom,
      XrayExtension::Ini => Self::Ini,
      XrayExtension::Lights => Self::Lights,
      // Logs, scripts and batch files that trees accumulate; nothing resolves them by reference.
      XrayExtension::Log | XrayExtension::Bat | XrayExtension::Py | XrayExtension::Cmd => Self::Misc,
      XrayExtension::Ltx => Self::Ltx,
      XrayExtension::Ogf => Self::Ogf,
      XrayExtension::Ogg => Self::Ogg,
      XrayExtension::Ogm => Self::Ogm,
      XrayExtension::Omf => Self::Omf,
      XrayExtension::Ppe => Self::Ppe,
      XrayExtension::Ps
      | XrayExtension::S
      | XrayExtension::S_
      | XrayExtension::H
      | XrayExtension::Vs
      | XrayExtension::Cs
      | XrayExtension::Hs
      | XrayExtension::Ds
      | XrayExtension::Gs
      | XrayExtension::Hlsl
      | XrayExtension::Lua => Self::Shader,
      XrayExtension::PsStatic => Self::PsStatic,
      XrayExtension::Script => Self::Script,
      XrayExtension::Seq | XrayExtension::Seq_ => Self::Seq,
      XrayExtension::SndStatic => Self::SndStatic,
      XrayExtension::Som => Self::Som,
      XrayExtension::Spawn => Self::Spawn,
      XrayExtension::Thm => Self::Thm,
      XrayExtension::Wallmarks => Self::Wallmarks,
      XrayExtension::Xr => Self::XrPack,
      XrayExtension::Bmp
      | XrayExtension::Tga
      | XrayExtension::Png
      | XrayExtension::Jpg
      | XrayExtension::Jpeg
      | XrayExtension::Flac
      | XrayExtension::Wav
      | XrayExtension::Htm
      | XrayExtension::Html
      | XrayExtension::Json
      | XrayExtension::Md
      // SDK source of an OGF, which no game tree resolves by reference.
      | XrayExtension::Object
      | XrayExtension::Ts
      | XrayExtension::Txt
      | XrayExtension::Xml => return None,
    })
  }

  /// Returns the kind a logical path names, from its extension or, for a level bundle, from its name.
  pub fn from_logical_path(path: &str) -> Option<Self> {
    if let Some(asset_type) = XrayExtensionOf::of(path).known().and_then(Self::of) {
      return Some(asset_type);
    }

    // Only a path without a known extension gets here, as the `level` file of a level bundle does.
    path.ends_with("level").then_some(Self::Level)
  }
}

#[cfg(test)]
mod tests {
  use xrf_extension::XrayExtension;

  use super::{XrayAssetRules, XrayAssetType};

  fn rules(asset_type: XrayAssetType) -> XrayAssetRules {
    asset_type.get_rules().expect("kind has a canonical home")
  }

  #[test]
  fn answers_no_rules_for_kinds_without_one_home() {
    // Neither is one directory with one extension: `Level` has a directory per level, and `Shader` has many extensions.
    assert!(XrayAssetType::Level.get_rules().is_none());
    assert!(XrayAssetType::Shader.get_rules().is_none());
  }

  #[test]
  fn names_the_loaded_extension_undotted_so_no_caller_has_to_trim_one() {
    assert_eq!(rules(XrayAssetType::Dds).extension, XrayExtension::Dds);
    assert_eq!(rules(XrayAssetType::Dds).extension.as_str(), "dds");
    assert_eq!(
      rules(XrayAssetType::Dds).authoring_extensions,
      &[XrayExtension::Tga, XrayExtension::Bmp, XrayExtension::Ogm]
    );
  }

  #[test]
  fn places_each_known_kind_under_its_engine_directory() {
    assert_eq!(rules(XrayAssetType::Ogf).directory, "meshes");
    assert_eq!(rules(XrayAssetType::Thm).directory, "textures");
    assert_eq!(rules(XrayAssetType::Ogg).directory, "sounds");
    assert_eq!(rules(XrayAssetType::Ltx).directory, "configs");
    assert_eq!(rules(XrayAssetType::Script).directory, "scripts");
    assert_eq!(rules(XrayAssetType::Ppe).directory, "anims");
    assert_eq!(rules(XrayAssetType::Seq).directory, "textures");
  }

  #[test]
  fn finds_a_texture_sequence_by_its_texture_reference() {
    let seq: XrayAssetRules = rules(XrayAssetType::Seq);

    assert_eq!(
      seq.to_logical_path(r"artifact\artifact_anim_dist"),
      r"artifact\artifact_anim_dist.seq"
    );
    // The engine strips the image extension from a texture's name before it looks for the sequence.
    assert_eq!(seq.to_logical_path(r"fx\fx_stalker.tga"), r"fx\fx_stalker.seq");
    assert_eq!(seq.to_logical_path(r"fx\fx_stalker.dds"), r"fx\fx_stalker.seq");
  }

  #[test]
  fn reads_a_kind_off_an_extension() {
    assert_eq!(
      XrayAssetType::from_logical_path("shaders\\lod.s"),
      Some(XrayAssetType::Shader)
    );
    assert_eq!(
      XrayAssetType::from_logical_path("shaders\\model.ps"),
      Some(XrayAssetType::Shader)
    );
    assert_eq!(
      XrayAssetType::from_logical_path("textures\\wpn\\ak74.dds"),
      Some(XrayAssetType::Dds)
    );
    // A level bundle's own file has no extension.
    assert_eq!(
      XrayAssetType::from_logical_path("levels\\l01_escape\\level"),
      Some(XrayAssetType::Level)
    );
    assert_eq!(XrayAssetType::from_logical_path("readme"), None);
  }

  #[test]
  fn gathers_the_spellings_the_engine_loads_the_same_way() {
    for extension in [XrayExtension::Anm, XrayExtension::Anm1] {
      assert_eq!(XrayAssetType::of(extension), Some(XrayAssetType::Anm));
    }

    for extension in [
      XrayExtension::Ps,
      XrayExtension::S,
      XrayExtension::S_,
      XrayExtension::H,
      XrayExtension::Vs,
      XrayExtension::Cs,
      XrayExtension::Hs,
      XrayExtension::Ds,
      XrayExtension::Gs,
      XrayExtension::Hlsl,
      XrayExtension::Lua,
    ] {
      assert_eq!(XrayAssetType::of(extension), Some(XrayAssetType::Shader));
    }

    for extension in [XrayExtension::Seq, XrayExtension::Seq_] {
      assert_eq!(XrayAssetType::of(extension), Some(XrayAssetType::Seq));
    }

    for extension in [
      XrayExtension::Log,
      XrayExtension::Bat,
      XrayExtension::Py,
      XrayExtension::Cmd,
    ] {
      assert_eq!(XrayAssetType::of(extension), Some(XrayAssetType::Misc));
    }
  }

  #[test]
  fn later_renderer_spellings_are_shader_sources_and_not_game_scripts() {
    assert_eq!(XrayAssetType::of(XrayExtension::Lua), Some(XrayAssetType::Shader));
    assert_eq!(XrayAssetType::of(XrayExtension::Hlsl), Some(XrayAssetType::Shader));
    assert_eq!(XrayAssetType::of(XrayExtension::Script), Some(XrayAssetType::Script));

    // Renderer script with a leading dot, `.s` in older trees and `.lua` in later ones.
    assert_eq!(
      XrayAssetType::from_logical_path("shaders\\r1\\.lua"),
      Some(XrayAssetType::Shader)
    );
    assert_eq!(
      XrayAssetType::from_logical_path("shaders\\d3d11\\accum_base.ps.hlsl"),
      Some(XrayAssetType::Shader)
    );
    // A script of the engine's own loader keeps its kind, extension and home.
    assert_eq!(
      XrayAssetType::from_logical_path("scripts\\xr_logic.script"),
      Some(XrayAssetType::Script)
    );
    assert_eq!(
      rules(XrayAssetType::Script).to_logical_path("xr_logic"),
      "xr_logic.script"
    );
  }

  #[test]
  fn names_no_kind_for_a_spelling_no_mounted_world_resolves_by_kind() {
    // `ps_static` is an asset and `png` is not, though a gamedata tree holds both.
    assert_eq!(
      XrayAssetType::of(XrayExtension::PsStatic),
      Some(XrayAssetType::PsStatic)
    );
    assert_eq!(XrayAssetType::of(XrayExtension::Png), None);
    assert_eq!(XrayAssetType::of(XrayExtension::Tga), None);
    assert_eq!(XrayAssetType::of(XrayExtension::Xml), None);
  }

  #[test]
  fn strips_the_implied_root_and_extension_from_a_sound_name() {
    assert_eq!(
      XrayAssetType::sound_reference_name(" sounds/weapons/ak74_shot.ogg "),
      "weapons\\ak74_shot"
    );
    assert_eq!(
      XrayAssetType::sound_reference_name("Weapons\\AK74_Shot"),
      "weapons\\ak74_shot"
    );
  }

  #[test]
  fn keeps_a_sound_name_that_merely_ends_in_the_letters() {
    assert_eq!(
      XrayAssetType::sound_reference_name("weapons\\ak74_myogg"),
      "weapons\\ak74_myogg"
    );
    assert_eq!(XrayAssetType::sound_reference_name("weapons\\ogg"), "weapons\\ogg");
  }

  #[test]
  fn leaves_a_sound_directory_carrying_the_dot_alone() {
    // A name without an extension inside `sounds.old\` keeps its last directory.
    assert_eq!(
      XrayAssetType::sound_reference_name("weapons.old\\ak74_shot"),
      "weapons.old\\ak74_shot"
    );
  }

  #[test]
  fn reads_a_kind_off_an_extension_whatever_case_a_name_was_authored_in() {
    // Name tables keep names as written, and archives built on Windows hold plenty of upper case.
    assert_eq!(
      XrayAssetType::from_logical_path("TEXTURES\\WPN\\AK74.DDS"),
      Some(XrayAssetType::Dds)
    );
    assert_eq!(
      XrayAssetType::from_logical_path("Shaders\\R1\\.S"),
      Some(XrayAssetType::Shader)
    );
  }
}
