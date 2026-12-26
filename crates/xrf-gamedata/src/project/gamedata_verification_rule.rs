use xrf_enum_derive::EnumDisplay;

/// Stable rule identifiers of gamedata findings.
#[derive(Clone, Copy, Debug, EnumDisplay, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum GamedataVerificationRule {
  #[display("animations.hud-item")]
  AnimationsHudItem,
  #[display("animations.motion-collision")]
  AnimationsMotionCollision,
  /// Object motion channel with a key earlier than the one before it, which the engine's span search misreads.
  #[display("animations.object-motion-key-order")]
  AnimationsObjectMotionKeyOrder,
  /// Object motion (`.anm`) that does not read.
  #[display("animations.object-motion-read")]
  AnimationsObjectMotionRead,
  /// Object motion that does not write back to the same bytes.
  #[display("animations.object-motion-round-trip")]
  AnimationsObjectMotionRoundTrip,
  /// Object motion channel that evaluates to a non-finite number.
  #[display("animations.object-motion-value")]
  AnimationsObjectMotionValue,
  #[display("animations.player-hud")]
  AnimationsPlayerHud,
  /// Post-process effect channel with a key earlier than the one before it, which the engine's span search misreads.
  #[display("animations.post-process-key-order")]
  AnimationsPostProcessKeyOrder,
  /// Post-process effect whose noise granularity reaches zero or below while it plays, which stops the engine.
  #[display("animations.post-process-noise-granularity")]
  AnimationsPostProcessNoiseGranularity,
  /// Post-process effect (`.ppe`) that does not read.
  #[display("animations.post-process-read")]
  AnimationsPostProcessRead,
  /// Post-process effect that does not write back to the same bytes.
  #[display("animations.post-process-round-trip")]
  AnimationsPostProcessRoundTrip,
  /// Post-process effect channel that evaluates to a non-finite number.
  #[display("animations.post-process-value")]
  AnimationsPostProcessValue,
  #[display("checks.execution")]
  CheckExecution,
  #[display("collisions.unreachable")]
  CollisionsUnreachable,
  /// Archived files that the engine registers outside the gamedata directory, which no check reaches.
  #[display("coverage.outside-gamedata")]
  CoverageOutsideGamedata,
  #[display("coverage.skipped-mount")]
  CoverageSkippedMount,
  /// Specific character with both `no_random` and `team_default`, which the engine asserts on when loading it.
  #[display("dialog.character-flags")]
  DialogCharacterFlags,
  /// Repeated declaration of a dialog, character, profile or info portion id, which the engine skips.
  #[display("dialog.duplicate")]
  DialogDuplicate,
  /// Dialog, character or profile file that `system.ltx` lists and the tree lacks, which the engine asserts on.
  #[display("dialog.file-missing")]
  DialogFileMissing,
  /// Dialog or partner file that `system.ltx` does not list, so the engine never loads it.
  #[display("dialog.file-unlisted")]
  DialogFileUnlisted,
  /// Listed dialog, character or profile file with a parse error or a missing `#include`, which
  /// `XMLDocument::ParseFile` asserts on.
  #[display("dialog.file-invalid")]
  DialogFileInvalid,
  /// Precondition, action, script text or `init_func` of a dialog that names a function no script defines.
  #[display("dialog.functor-missing")]
  DialogFunctorMissing,
  /// Undeclared `help_dialog` of a `wounded` logic section, which leaves the NPC unhealable.
  #[display("dialog.heal-missing")]
  DialogHealMissing,
  /// Undeclared start dialog of a `meet` or `wounded` logic section.
  #[display("dialog.logic-missing")]
  DialogLogicMissing,
  /// Undeclared dialog of a character or info portion.
  #[display("dialog.offer-missing")]
  DialogOfferMissing,
  /// Partner file that the engine may skip: an info portion file that is missing or does not read, which Call of
  /// Pripyat loads without `crashOnFail`, or any unreadable partner file when `system.ltx` lists none.
  #[display("dialog.partner-unreadable")]
  DialogPartnerUnreadable,
  /// Dialog the engine cannot open: its phrase list has no phrase `0`, or it has neither a phrase list nor an
  /// `init_func`.
  #[display("dialog.phrase-entry")]
  DialogPhraseEntry,
  /// Phrase reached from phrase `0` whose `next` names an unlisted phrase.
  #[display("dialog.phrase-next")]
  DialogPhraseNext,
  /// Phrases that phrase `0` does not reach, so the engine never loads them.
  #[display("dialog.phrase-unreachable")]
  DialogPhraseUnreachable,
  /// Profile that no NPC can be spawned with, because its pinned character is undeclared or its class has no
  /// `team_default` character, or a `character_profile` naming an undeclared profile.
  #[display("dialog.profile-unresolved")]
  DialogProfileUnresolved,
  /// NPC of a spawn file or spawned squad whose character or profile is undeclared or does not resolve, which the
  /// engine asserts on when creating it.
  #[display("dialog.spawn-unresolved")]
  DialogSpawnUnresolved,
  /// Undeclared squad that a config spawns, or undeclared NPC section that a squad lists, which `alife():create`
  /// asserts on.
  #[display("dialog.squad-missing")]
  DialogSquadMissing,
  /// Phrase without text in a language the game ships, which the engine shows as its key.
  #[display("dialog.text-missing")]
  DialogTextMissing,
  /// Dialog file that is not judged, though the engine does not assert on it: one that only this reader cannot model,
  /// such as one with dialogs from an `#include`, or an unreadable one when `system.ltx` lists no dialog files.
  #[display("dialog.unreadable")]
  DialogUnreadable,
  /// Missing texture that an environment config names.
  #[display("environment.asset")]
  EnvironmentAsset,
  /// Value the engine loads, but against a convention strong enough to suggest a mistake.
  #[display("environment.convention")]
  EnvironmentConvention,
  /// Value the engine refuses or misreads.
  #[display("environment.engine")]
  EnvironmentEngine,
  /// Section that names another one the engine cannot find.
  #[display("environment.reference")]
  EnvironmentReference,
  /// Info portion that a condlist or dialog reads and nothing gives, often a misspelling.
  #[display("info-portion.read-only")]
  InfoPortionReadOnly,
  /// Info portion that something gives, that nothing reads, and whose declaration does nothing.
  #[display("info-portion.unread")]
  InfoPortionUnread,
  /// Info portion that nothing gives, though its declaration opens a dialog or takes other portions away.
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
  /// Collision face with an undefined or dynamic material, which stops level loading.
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
  /// Statement that the engine loads and then ignores, as reported by the LTX dialect.
  #[display("ltx.dialect")]
  LtxDialect,
  #[display("ltx.formatting")]
  LtxFormatting,
  #[display("ltx.schema")]
  LtxSchema,
  #[display("ltx.verification")]
  LtxVerification,
  /// Material that the engine looks up by a fixed name and the library does not define as needed.
  #[display("materials.engine")]
  MaterialsEngine,
  /// Game material library that is missing or does not read.
  #[display("materials.library")]
  MaterialsLibrary,
  /// Pair list with more entries than the engine's assertion allows.
  #[display("materials.list")]
  MaterialsList,
  /// Missing wallmark texture that a pair names.
  #[display("materials.mark")]
  MaterialsMark,
  /// Pair with a material number the library does not define.
  #[display("materials.pair")]
  MaterialsPair,
  /// Config or spawn object naming a material the library does not define.
  #[display("materials.reference")]
  MaterialsReference,
  #[display("meshes.chunk-residue")]
  MeshesChunkResidue,
  /// Bone with a material that is undefined or not dynamic.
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
  /// Runtime script that does not read as Windows-1251 text.
  #[display("scripts.read")]
  ScriptsRead,
  /// Runtime script that LuaJIT's parser rejects.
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
