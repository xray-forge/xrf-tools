# Checks and rules

Each finding of [`xray-gamedata verify`](/cli/guides/check-gamedata) names a rule. This page says what every rule means,
by the check it belongs to. The names of the checks are the values of [`--checks`](/cli/xray-gamedata/verify#checks).

A finding is a failure unless the table says "Warning". Warnings fail the check only with
[`--strict`](/cli/xray-gamedata/verify#strict).

## Always checked

These rules run with every selection of checks.

| Rule                        | Found when                                                                                    |
| --------------------------- | --------------------------------------------------------------------------------------------- |
| `collisions.unreachable`    | Two files in one archive or directory have the same path for the engine, so one is never read |
| `coverage.skipped-mount`    | An archive or directory of the game could not be opened, so nothing in it was checked         |
| `coverage.outside-gamedata` | An archive puts files outside `gamedata`, so they were not checked                            |
| `checks.execution`          | A check stopped with an error of its own                                                      |

A file that replaces one of less importance, as a mod does, is no finding.
[Find where a file comes from](/cli/guides/find-files) shows those.

## animations

Reads the animations of weapons and devices in the player's hands, every object motion (`.anm`, `.anm1`) and every
screen effect (`.ppe`).

| Rule                                        | Found when                                                                                                          |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `animations.hud-item`                       | A weapon or device names a motion that its model does not have                                                      |
| `animations.motion-collision`               | Two motion files of one pair of hands have a motion of the same name, so it is unclear which one plays              |
| `animations.player-hud`                     | A pair of hands has no model or no motions, a motion file does not read, or a motion that a weapon plays is missing |
| `animations.object-motion-read`             | An object motion does not read, for example because it is cut off                                                   |
| `animations.object-motion-round-trip`       | An object motion holds data that the tools would lose on saving                                                     |
| `animations.object-motion-key-order`        | A key of an object motion is earlier than the one before it                                                         |
| `animations.object-motion-value`            | A value of an object motion is not a finite number at some time                                                     |
| `animations.post-process-read`              | A screen effect does not read                                                                                       |
| `animations.post-process-round-trip`        | A screen effect holds data that the tools would lose on saving                                                      |
| `animations.post-process-key-order`         | A key of a screen effect is earlier than the one before it                                                          |
| `animations.post-process-value`             | A value of a screen effect is not a finite number at some time                                                      |
| `animations.post-process-noise-granularity` | The grain of the noise reaches zero while the effect plays, which stops the engine                                  |

A missing item motion is no finding where the engine plays `idle` instead.

For a motion that some hands lack, the finding says what happens in the game: Call of Pripyat's engine stops, and
Anomaly's plays `hand_idle_doun` if the hands have it.

## dialogs

Reads the dialogs, characters, profiles and info portions that `system.ltx` lists, the logic of NPCs, and the NPCs that
spawns and squads place. If an id is declared twice, the first counts, as in the engine.

| Rule                        | Found when                                                                                         |
| --------------------------- | -------------------------------------------------------------------------------------------------- |
| `dialog.offer-missing`      | A character or an info portion offers a dialog that does not exist                                 |
| `dialog.functor-missing`    | A dialog calls a script function that does not exist                                               |
| `dialog.spawn-unresolved`   | An NPC placed by a spawn or a squad has a character or profile that does not exist or fits nobody  |
| `dialog.squad-missing`      | A config creates a squad that does not exist, or a squad has an NPC section that does not exist    |
| `dialog.character-flags`    | A character has both `no_random` and `team_default`, which the engine refuses                      |
| `dialog.phrase-entry`       | A dialog has no phrase `0` to start with, or no phrases and no `init_func`                         |
| `dialog.phrase-next`        | A phrase leads to one that the dialog does not have                                                |
| `dialog.logic-missing`      | `meet_dialog` or `help_start_dialog` in an NPC's logic names a dialog that does not exist          |
| `dialog.file-missing`       | `system.ltx` lists a dialog, character or profile file that does not exist                         |
| `dialog.file-invalid`       | Such a file has an XML error or includes a file that does not exist                                |
| `dialog.heal-missing`       | Warning. `help_dialog` names a dialog that does not exist, so the wounded NPC cannot be healed     |
| `dialog.profile-unresolved` | Warning. A profile fits no character, but nothing in the files spawns an NPC with it               |
| `dialog.phrase-unreachable` | Warning. No path leads from phrase `0` to a phrase, so it is never said                            |
| `dialog.text-missing`       | Warning. A phrase has no text in one of the game's languages, so its key is shown                  |
| `dialog.file-unlisted`      | Warning. `system.ltx` does not list a dialog or character file, so the engine ignores it           |
| `dialog.duplicate`          | Warning. A dialog, character, profile or info portion is declared again, which the engine ignores  |
| `dialog.unreadable`         | Warning. A dialog file was not checked, for example because it includes dialogs from another file  |
| `dialog.partner-unreadable` | Warning. An info portion or character file was not checked, because it is missing or does not read |

- Scripts can create squads and NPCs by names they put together while the game runs. The check cannot see those, so a
  missing NPC section that only unused squads name is a warning.
- A `gamedata` directory without scripts gets no `dialog.functor-missing` findings.

## environment

Reads the weather under `configs\environment`: cycles, effects, suns, thunderbolts and ambient sounds.

| Rule                     | Found when                                                                                         |
| ------------------------ | -------------------------------------------------------------------------------------------------- |
| `environment.engine`     | The engine refuses a value, or reads something other than what is written                          |
| `environment.reference`  | A section names another one that does not exist                                                    |
| `environment.convention` | The engine corrects a value or complains about it, or a definition that nothing uses has a problem |
| `environment.asset`      | A texture of the sky or clouds does not exist                                                      |

## info-portions

Finds info portions that are read but never given, and the reverse. The engine accepts any name without complaint, so a
misspelled one stops a quest silently.

| Rule                       | Found when                                                                                                           |
| -------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| `info-portion.read-only`   | Warning. Something waits for an info portion that nothing gives. The finding suggests a similar name if there is one |
| `info-portion.unread`      | Warning. An info portion is given, but nothing reads it and having it does nothing                                   |
| `info-portion.unreachable` | Warning. The declaration of an info portion opens a dialog or removes other portions, but nothing gives it           |

- Conditions and effects in configs count (`{+name}`, `%+name%`), and so do dialogs, documents, NPC logic and scripts.
- In scripts, a name counts as given or read when it is passed to a function such as `give_info_portion` or
  `has_alife_info`. A name that a script stores in a table or puts together from parts may count as both, so some
  mistakes stay unnoticed.
- A common cause of `info-portion.unread` is an effect written with the wrong sign, such as `%+restore_health%` for
  `%=restore_health%`.
- The check does not run on a directory without scripts.

## levels

Compares the levels with each other, with the game's list of levels and with the files they need.

| Rule                       | Found when                                                                                                             |
| -------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `levels.missing-bundle`    | The game graph has a level without a directory in `levels`                                                             |
| `levels.orphan-bundle`     | No game graph has the level                                                                                            |
| `levels.undeclared-map`    | The configs declare no map for a level of the game graph                                                               |
| `levels.graph-duplicate`   | A game graph has two levels of the same name or number                                                                 |
| `levels.roster-conflict`   | Two game graphs disagree about the number or identity of a level                                                       |
| `levels.missing-file`      | A level lacks a file it needs, such as `level.cform`, or `level.ai` if the game graph has the level                    |
| `levels.file-empty`        | Such a file is empty                                                                                                   |
| `levels.file-truncated`    | A file of the level is cut off or does not read                                                                        |
| `levels.details-pair`      | A level has only one of the two files that grass needs                                                                 |
| `levels.ltx-read`          | `level.ltx` does not read                                                                                              |
| `levels.map-texture`       | The picture of the level's map does not exist                                                                          |
| `levels.header-version`    | `level` has a version that the engine does not load                                                                    |
| `levels.cform-version`     | `level.cform` has a version that the engine does not load                                                              |
| `levels.ai-version`        | `level.ai` has a version that the engine does not load                                                                 |
| `levels.level-guid`        | `level.ai` is not the one the game's spawn was built with, which stops the engine                                      |
| `levels.ai-guid`           | `level.ai` does not match the table that connects it to the game graph, which stops the engine                         |
| `levels.graph-guid`        | That table belongs to another game graph, which stops the engine                                                       |
| `levels.ai-node-count`     | That table and `level.ai` have different numbers of nodes. The engine does not notice, and NPCs take wrong paths       |
| `levels.shaders-chunk`     | The level has no usable list of shaders                                                                                |
| `levels.shader-reference`  | The level uses a shader that `shaders.xr` does not have, or its name is damaged                                        |
| `levels.texture-reference` | The level uses a texture that does not exist                                                                           |
| `levels.game-material`     | Collision is made of a material that `gamemtl.xr` does not have, or of one for moving objects. The level does not load |

If the identity of `level.ai` does not match, [build the spawn again](/cli/guides/build-level#update-the-game-s-spawn).
[`xray-level verify`](/cli/guides/inspect-level#check-a-level) checks the geometry of one level more closely.

## ltx

If a config has a syntax error, the check stops there, names the file and reports nothing else. Correct it and run the
check again.

| Rule               | Found when                                                                                                |
| ------------------ | --------------------------------------------------------------------------------------------------------- |
| `ltx.verification` | A config includes a missing file, or a section inherits from one that does not exist or is not loaded yet |
| `ltx.schema`       | A section breaks the rules of its schema, or names a schema that does not exist                           |
| `ltx.dialect`      | The engine loads a line and then ignores it, such as a patch of a section that does not exist             |
| `ltx.formatting`   | The file is not formatted the way [`ltx format`](/cli/ltx/format) writes it                               |

## materials

Reads `gamemtl.xr`, the library of game materials. When the file is missing or does not read, only this check fails; the
others leave out what they would look up in it.

| Rule                  | Found when                                                                                           |
| --------------------- | ---------------------------------------------------------------------------------------------------- |
| `materials.library`   | The library is missing or does not read                                                              |
| `materials.engine`    | A material the engine needs by name, such as `default` or `objects\bullet`, is missing or not usable |
| `materials.pair`      | A pair of materials refers to one that does not exist                                                |
| `materials.list`      | A pair has more than six sounds, or more than four particles or marks, which stops the engine        |
| `materials.mark`      | The texture of a mark, such as a bullet hole, does not exist                                         |
| `materials.reference` | A config or a ladder in a spawn names a material that does not exist                                 |

## meshes

| Rule                       | Found when                                                                                                                     |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `meshes.read`              | A model does not read                                                                                                          |
| `meshes.validation`        | A model uses a texture or shader that does not exist, or its geometry is damaged                                               |
| `meshes.motion-validation` | A motion file that a model uses does not exist, or does not fit its bones                                                      |
| `meshes.motion-read`       | A motion file that a model uses does not read                                                                                  |
| `meshes.motion-label`      | The names inside a motion file differ from its list of motions                                                                 |
| `meshes.game-material`     | A bone is made of a material that does not exist, or of one for things that do not move. This stops the engine                 |
| `meshes.shader-library`    | `shaders.xr` does not read                                                                                                     |
| `meshes.chunk-residue`     | A model has bytes the engine never reads, or a wrong size of one part. [`xray-ogf fix`](/cli/xray-ogf/fix) repairs known cases |

## particles

| Rule                | Found when                                              |
| ------------------- | ------------------------------------------------------- |
| `particles.library` | `particles.xr` does not read                            |
| `particles.texture` | A particle effect uses a missing or unsupported texture |

## particles-usage

| Rule                                | Found when                                                                           |
| ----------------------------------- | ------------------------------------------------------------------------------------ |
| `particles-usage.reference`         | A config, a spawn or a pair of materials names a particle effect that does not exist |
| `particles-usage.spawn`             | A spawn does not read, so its particles were not checked                             |
| `particles-usage.spawn-custom-data` | The settings of a spawned object do not read, so their particles were not checked    |

## scripts

| Rule             | Found when                                                        |
| ---------------- | ----------------------------------------------------------------- |
| `scripts.read`   | A script is not text in the Windows-1251 encoding                 |
| `scripts.syntax` | A script has a syntax error. The finding has LuaJIT's own message |

## shaders

| Rule                      | Found when                                    |
| ------------------------- | --------------------------------------------- |
| `shaders.renderer-root`   | The shaders of a renderer are missing         |
| `shaders.source-read`     | A shader does not read                        |
| `shaders.include-missing` | A shader includes a file that does not exist  |
| `shaders.include-cycle`   | Shaders include each other in a circle        |
| `shaders.include-syntax`  | An `#include` line is damaged                 |
| `shaders.lua-syntax`      | The Lua script of a shader has a syntax error |

## sounds

| Rule                | Found when                                                                                                    |
| ------------------- | ------------------------------------------------------------------------------------------------------------- |
| `sounds.files`      | A sound does not read. With [`--strict`](/cli/xray-gamedata/verify#strict), every sound is decoded to its end |
| `sounds.references` | A config, an XML file or a pair of materials names a sound that does not exist                                |

## spawns

| Rule          | Found when                 |
| ------------- | -------------------------- |
| `spawns.read` | A spawn file does not read |

## textures

| Rule                        | Found when                                                                          | What to do                                                                   |
| --------------------------- | ----------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| `textures.read`             | A texture or its `.thm` does not read                                               | Replace the file                                                             |
| `textures.dds`              | The texture has a format that the engine does not support                           | [Convert it](/cli/dds/convert)                                               |
| `textures.bump`             | The `.thm` names a bump map that does not exist                                     | Restore the file, or [change or turn off the bump](/cli/xray-thm/patch-bump) |
| `textures.bump-companion`   | Warning. The bump map exists, but its second file, whose name ends in `#`, does not | Restore it, or [make both files again](/cli/dds/make-bump)                   |
| `textures.bump-declaration` | Warning. The `.thm` names a bump map in a way that the engine ignores               | [Correct the `.thm`](/cli/xray-thm/patch-bump)                               |
| `textures.chunk-residue`    | Warning. The `.thm` has bytes that the engine never reads                           | Harmless. Saving the `.thm` again removes them                               |

## weapons

`weapons.validation` finds each problem in the section of a weapon:

- a model, picture or motion file is missing or does not read;
- a required sound is not declared, or a sound does not exist;
- a sound with several layers is numbered wrongly, or has a volume or delay where none is allowed;
- a weapon that takes a grenade launcher lacks the motions that `anm_bore` needs with it.
