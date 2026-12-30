import { useInjection } from "@wirestate/react";
import { assetsCommands } from "@xrf/ipc/commands/assets";
import { SelectedSceneDescription } from "@xrf/ipc/types/xrf-editor-levels";
import { XrayRootKind, XrayRootProbe } from "@xrf/ipc/types/xrf-vfs";
import { Nullable } from "@xrf/types";
import { EditorTextAction } from "@xrf/ui/editor/text-action";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { BuildIcon } from "@xrf/ui/icons/build";
import { ReactElement, useCallback } from "react";

import { ELevelCompilerField } from "@/core/level/lib/compiler/level-compiler-field";
import { isPathPresent } from "@/core/path/presence";
import { EToolId } from "@/core/routing/tool";
import { THandOverPaths, useHandOverPaths } from "@/core/ui/form/use-hand-over-paths";
import {
  getLevelEditorBuildPaths,
  getLevelEditorGameRoot,
  ILevelEditorBuildPaths,
} from "@/tools/xray-level-editor/lib/build/level-editor-build-paths";
import { LevelEditorSceneService } from "@/tools/xray-level-editor/services/level-editor-scene";

/**
 * Reads the kind of a game root, or null when the probe fails.
 */
async function probeKind(root: string): Promise<Nullable<XrayRootKind>> {
  try {
    const probe: XrayRootProbe = await assetsCommands.probeRoot(root);

    return probe.kind;
  } catch {
    return null;
  }
}

/**
 * Toolbar action that opens the level compiler with the open scene's {@link getLevelEditorBuildPaths}.
 */
export function LevelEditorBuildAction({
  "data-testid": dataTestId = "level-editor-build-action",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const sceneService: LevelEditorSceneService = useInjection(LevelEditorSceneService);
  const handOverPaths: THandOverPaths = useHandOverPaths();

  const scene: Nullable<SelectedSceneDescription> = sceneService.scene.value;

  const onBuild = useCallback(async () => {
    if (!scene) {
      return;
    }

    const root: Nullable<string> = getLevelEditorGameRoot(scene);
    const paths: ILevelEditorBuildPaths = getLevelEditorBuildPaths(scene, root === null ? null : await probeKind(root));
    // Cleared when the decompile wrote no textures root: a missing path would block the form, and a remembered one
    // could belong to another scene.
    const isCut: boolean = await isPathPresent(paths.textures);

    handOverPaths(EToolId.XRAY_LEVEL_COMPILER, {
      [ELevelCompilerField.SOURCE]: paths.source,
      [ELevelCompilerField.DESTINATION]: paths.destination,
      [ELevelCompilerField.TEXTURES]: isCut ? paths.textures : null,
      // With no roots, the build reads the objects beside the scene.
      [ELevelCompilerField.OBJECTS]: paths.objects,
      ...(paths.gamedata ? { [ELevelCompilerField.GAMEDATA]: paths.gamedata } : {}),
      ...(paths.gameMaterials ? { [ELevelCompilerField.GAME_MATERIALS]: paths.gameMaterials } : {}),
    });
  }, [handOverPaths, scene]);

  return (
    <EditorTextAction
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Build"}
      description={
        scene
          ? "Open the level compiler holding this scene, its level directory in the gamedata beside its rawdata"
          : "Open a scene to build it"
      }
      icon={<BuildIcon />}
      isDisabled={!scene}
      onClick={onBuild}
    />
  );
}
