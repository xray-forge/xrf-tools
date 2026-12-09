use xrf_enum_derive::EnumDisplay;

/// Stable rule identifiers assigned to gamedata verification findings.
#[derive(Clone, Copy, Debug, EnumDisplay, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum GamedataVerificationRule {
  #[display("animations.hud-item")]
  AnimationsHudItem,
  #[display("animations.motion-collision")]
  AnimationsMotionCollision,
  /// An object motion channel with a key earlier than the one before it, which the engine's span search misreads.
  #[display("animations.object-motion-key-order")]
  AnimationsObjectMotionKeyOrder,
  /// An object motion (`.anm`) that does not read.
  #[display("animations.object-motion-read")]
  AnimationsObjectMotionRead,
  /// An object motion that does not write back to the bytes it was read from.
  #[display("animations.object-motion-round-trip")]
  AnimationsObjectMotionRoundTrip,
  /// An object motion channel that evaluates to something other than a finite number.
  #[display("animations.object-motion-value")]
  AnimationsObjectMotionValue,
  #[display("animations.player-hud")]
  AnimationsPlayerHud,
  /// A post-process effect channel with a key earlier than the one before it, which the engine's span search misreads.
  #[display("animations.post-process-key-order")]
  AnimationsPostProcessKeyOrder,
  /// A post-process effect whose noise granularity reaches zero or below while it plays, which the engine stops on.
  #[display("animations.post-process-noise-granularity")]
  AnimationsPostProcessNoiseGranularity,
  /// A post-process effect (`.ppe`) that does not read.
  #[display("animations.post-process-read")]
  AnimationsPostProcessRead,
  /// A post-process effect that does not write back to the bytes it was read from.
  #[display("animations.post-process-round-trip")]
  AnimationsPostProcessRoundTrip,
  /// A post-process effect channel that evaluates to something other than a finite number.
  #[display("animations.post-process-value")]
  AnimationsPostProcessValue,
  #[display("checks.execution")]
  CheckExecution,
  #[display("collisions.unreachable")]
  CollisionsUnreachable,
  /// Archived files the engine registers outside the gamedata directory, which no check reaches.
  #[display("coverage.outside-gamedata")]
  CoverageOutsideGamedata,
  #[display("coverage.skipped-mount")]
  CoverageSkippedMount,
  /// A specific character marked both `no_random` and `team_default`, which the engine asserts on loading it.
  #[display("dialog.character-flags")]
  DialogCharacterFlags,
  /// A second declaration of a dialog, character, profile or info portion id, which the engine's id index skips.
  #[display("dialog.duplicate")]
  DialogDuplicate,
  /// A dialog, character or profile file `system.ltx` lists that the tree does not hold, which the engine asserts on.
  #[display("dialog.file-missing")]
  DialogFileMissing,
  /// A dialog or partner file `system.ltx` does not list, so the engine never loads what it declares.
  #[display("dialog.file-unlisted")]
  DialogFileUnlisted,
  /// A dialog, character or profile file `system.ltx` lists that does not read as the engine reads configs, a parse
  /// error or an `#include` the tree does not hold, which `XMLDocument::ParseFile` asserts on.
  #[display("dialog.file-invalid")]
  DialogFileInvalid,
  /// A precondition, action, script text or scripted dialog's `init_func` naming a function no script defines.
  #[display("dialog.functor-missing")]
  DialogFunctorMissing,
  /// A `wounded` logic section's `help_dialog` naming a dialog no dialog file declares, which leaves the NPC unhealable.
  #[display("dialog.heal-missing")]
  DialogHealMissing,
  /// A `meet` or `wounded` logic section's start dialog naming a dialog no dialog file declares.
  #[display("dialog.logic-missing")]
  DialogLogicMissing,
  /// A character or info portion offering a dialog no dialog file declares.
  #[display("dialog.offer-missing")]
  DialogOfferMissing,
  /// A partner file that does not read where the engine does not assert on it: an info portion file, which Call of
  /// Pripyat loads without `crashOnFail`, or any file of a tree whose `system.ltx` lists none; or a listed info portion
  /// file the tree does not hold, which the engine skips.
  #[display("dialog.partner-unreadable")]
  DialogPartnerUnreadable,
  /// A dialog the engine cannot open: no phrase `0` in its phrase list, or no phrase list and no `init_func`.
  #[display("dialog.phrase-entry")]
  DialogPhraseEntry,
  /// A phrase reached from phrase `0` whose `next` names a phrase the dialog does not list.
  #[display("dialog.phrase-next")]
  DialogPhraseNext,
  /// Phrases no path from phrase `0` reaches, which the engine never loads.
  #[display("dialog.phrase-unreachable")]
  DialogPhraseUnreachable,
  /// A profile no NPC can be spawned with, because its pinned character is not declared or its class has no
  /// `team_default` character, or a `character_profile` naming a profile nothing declares.
  #[display("dialog.profile-unresolved")]
  DialogProfileUnresolved,
  /// An NPC a spawn file or a spawned squad places as a character no file declares, or with a profile no file declares
  /// or no character resolves, which the engine asserts on when it creates the NPC.
  #[display("dialog.spawn-unresolved")]
  DialogSpawnUnresolved,
  /// A squad a config spawns that no section declares, or an NPC section a squad lists that none declares, which
  /// `alife():create` asserts on.
  #[display("dialog.squad-missing")]
  DialogSquadMissing,
  /// A phrase line with no text in a language the game ships, which the engine shows as its key.
  #[display("dialog.text-missing")]
  DialogTextMissing,
  /// A dialog file whose dialogs go unjudged though the engine does not assert on it: one only this reader cannot
  /// model, such as one an `#include` splices dialogs into, or an unreadable one in a tree whose `system.ltx` lists no
  /// dialog files.
  #[display("dialog.unreadable")]
  DialogUnreadable,
  /// A texture an environment config names that the game does not hold.
  #[display("environment.asset")]
  EnvironmentAsset,
  /// Loaded by the engine, against a convention strong enough to be a mistake.
  #[display("environment.convention")]
  EnvironmentConvention,
  /// Refused or misread by the engine.
  #[display("environment.engine")]
  EnvironmentEngine,
  /// A section naming another the engine cannot find.
  #[display("environment.reference")]
  EnvironmentReference,
  /// An info portion a condlist or dialog reads that no condlist, dialog, spawned item or script call gives, which a
  /// misspelling between the two sides leaves behind.
  #[display("info-portion.read-only")]
  InfoPortionReadOnly,
  /// An info portion something gives that no condlist, dialog or script reads and whose declaration does nothing,
  /// which is state nothing acts on.
  #[display("info-portion.unread")]
  InfoPortionUnread,
  /// An info portion whose declaration opens a dialog or takes other portions away, that nothing gives, so what the
  /// declaration does never happens.
  #[display("info-portion.unreachable")]
  InfoPortionUnreachable,
  #[display("levels.ai-guid")]
  LevelsAiGuid,
  #[display("levels.ai-node-count")]
  LevelsAiNodeCount,
  #[display("levels.ai-version")]
  LevelsAiVersion,
  #[display("levels.cform-version")]
  LevelsCformVersion,
  #[display("levels.details-pair")]
  LevelsDetailsPair,
  #[display("levels.file-empty")]
  LevelsFileEmpty,
  #[display("levels.file-truncated")]
  LevelsFileTruncated,
  /// A collision face made of a material the library does not define, or of a dynamic one, which stops level loading.
  #[display("levels.game-material")]
  LevelsGameMaterial,
  #[display("levels.graph-duplicate")]
  LevelsGraphDuplicate,
  #[display("levels.graph-guid")]
  LevelsGraphGuid,
  #[display("levels.header-version")]
  LevelsHeaderVersion,
  #[display("levels.level-guid")]
  LevelsLevelGuid,
  #[display("levels.ltx-read")]
  LevelsLtxRead,
  #[display("levels.map-texture")]
  LevelsMapTexture,
  #[display("levels.missing-bundle")]
  LevelsMissingBundle,
  #[display("levels.missing-file")]
  LevelsMissingFile,
  #[display("levels.orphan-bundle")]
  LevelsOrphanBundle,
  #[display("levels.roster-conflict")]
  LevelsRosterConflict,
  #[display("levels.shader-reference")]
  LevelsShaderReference,
  #[display("levels.shaders-chunk")]
  LevelsShadersChunk,
  #[display("levels.texture-reference")]
  LevelsTextureReference,
  #[display("levels.undeclared-map")]
  LevelsUndeclaredMap,
  /// A statement the LTX dialect reports the engine loads and then ignores.
  #[display("ltx.dialect")]
  LtxDialect,
  #[display("ltx.formatting")]
  LtxFormatting,
  #[display("ltx.schema")]
  LtxSchema,
  #[display("ltx.verification")]
  LtxVerification,
  /// A material the engine looks up by a name of its own that the library does not define as the engine needs it.
  #[display("materials.engine")]
  MaterialsEngine,
  /// The game material library is missing or does not read.
  #[display("materials.library")]
  MaterialsLibrary,
  /// A pair list holding more entries than the engine's load asserts it may.
  #[display("materials.list")]
  MaterialsList,
  /// A wallmark texture a pair names that the game does not hold.
  #[display("materials.mark")]
  MaterialsMark,
  /// A pair naming a material number the library does not define.
  #[display("materials.pair")]
  MaterialsPair,
  /// A config or spawn object naming a material the library does not define.
  #[display("materials.reference")]
  MaterialsReference,
  #[display("meshes.chunk-residue")]
  MeshesChunkResidue,
  /// A bone made of a material the library does not define, or of one that is not dynamic.
  #[display("meshes.game-material")]
  MeshesGameMaterial,
  #[display("meshes.motion-label")]
  MeshesMotionLabel,
  #[display("meshes.motion-read")]
  MeshesMotionRead,
  #[display("meshes.motion-validation")]
  MeshesMotionValidation,
  #[display("meshes.read")]
  MeshesRead,
  #[display("meshes.shader-library")]
  MeshesShaderLibrary,
  #[display("meshes.validation")]
  MeshesValidation,
  #[display("particles.library")]
  ParticlesLibrary,
  #[display("particles.texture")]
  ParticlesTexture,
  #[display("particles-usage.reference")]
  ParticlesUsageReference,
  #[display("particles-usage.spawn")]
  ParticlesUsageSpawn,
  #[display("particles-usage.spawn-custom-data")]
  ParticlesUsageSpawnCustomData,
  /// A runtime script that does not read as Windows-1251 text.
  #[display("scripts.read")]
  ScriptsRead,
  /// A runtime script LuaJIT's parser rejects.
  #[display("scripts.syntax")]
  ScriptsSyntax,
  #[display("shaders.include-cycle")]
  ShadersIncludeCycle,
  #[display("shaders.include-missing")]
  ShadersIncludeMissing,
  #[display("shaders.include-syntax")]
  ShadersIncludeSyntax,
  #[display("shaders.lua-syntax")]
  ShadersLuaSyntax,
  #[display("shaders.renderer-root")]
  ShadersRendererRoot,
  #[display("shaders.source-read")]
  ShadersSourceRead,
  #[display("sounds.files")]
  SoundsFiles,
  #[display("sounds.references")]
  SoundsReferences,
  #[display("spawns.read")]
  SpawnsRead,
  #[display("textures.bump")]
  TexturesBump,
  #[display("textures.bump-companion")]
  TexturesBumpCompanion,
  #[display("textures.bump-declaration")]
  TexturesBumpDeclaration,
  #[display("textures.chunk-residue")]
  TexturesChunkResidue,
  #[display("textures.read")]
  TexturesRead,
  #[display("textures.dds")]
  TexturesValidation,
  #[display("weapons.validation")]
  WeaponsValidation,
}

#[cfg(test)]
mod tests {
  use super::GamedataVerificationRule;

  #[test]
  fn displays_stable_rule_ids() {
    assert_eq!(
      GamedataVerificationRule::ParticlesUsageSpawnCustomData.to_string(),
      "particles-usage.spawn-custom-data"
    );
    assert_eq!(
      GamedataVerificationRule::ShadersIncludeMissing.to_string(),
      "shaders.include-missing"
    );
  }
}
