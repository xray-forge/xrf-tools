import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { AccountTreeIcon } from "@xrf/ui/icons/account-tree";
import { ReactElement, useCallback } from "react";

import { EToolId } from "@/core/routing/tool";
import { ESpawnCompilerField } from "@/core/spawn/lib/compiler/spawn-compiler-field";
import { THandOverPaths, useHandOverPaths } from "@/core/ui/form/use-hand-over-paths";
import { getSpawnHandOverPaths, ISpawnHandOverPaths } from "@/tools/xray-level-compiler/lib/spawn-hand-over-paths";

interface ILevelBuildSpawnActionProps extends BaseComponentProps {
  /** Level directory of the build, or null to disable the action. */
  level: Nullable<string>;
  /** Game data of the compile, whose level list names the level. */
  gamedata: Nullable<string>;
}

/**
 * Action that opens the spawn compiler for a built level, with the paths of {@link getSpawnHandOverPaths}.
 */
export function LevelBuildSpawnAction({
  "data-testid": dataTestId = "level-build-spawn-action",
  id,
  className,
  level,
  gamedata,
}: ILevelBuildSpawnActionProps): ReactElement {
  const handOverPaths: THandOverPaths = useHandOverPaths();

  const onBuildSpawn = useCallback(() => {
    if (!level) {
      return;
    }

    const paths: ISpawnHandOverPaths = getSpawnHandOverPaths(level, gamedata);

    handOverPaths(EToolId.XRAY_SPAWN_COMPILER, {
      [ESpawnCompilerField.LEVELS_ROOT]: paths.levelsRoot,
      [ESpawnCompilerField.DESTINATION]: paths.destination,
      ...(paths.gamedata ? { [ESpawnCompilerField.GAMEDATA]: paths.gamedata } : {}),
    });
  }, [gamedata, handOverPaths, level]);

  return (
    <Button
      data-testid={dataTestId}
      id={id}
      className={className}
      size={"small"}
      variant={"text"}
      disabled={!level}
      startIcon={<AccountTreeIcon fontSize={"small"} />}
      onClick={onBuildSpawn}
    >
      Build spawn
    </Button>
  );
}
