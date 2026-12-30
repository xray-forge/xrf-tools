import { Nullable } from "@xrf/types";
import { useEffect, useState } from "react";

import { isPathPresent } from "@/core/path/presence";
import { getSceneDetailsPart } from "@/tools/xray-level-compiler/lib/scene-details";

/**
 * Whether a scene holds details, stored with the scene's path.
 */
interface ISceneDetailsAnswer {
  scenePath: string;
  hasDetails: boolean;
}

/**
 * Returns whether a scene holds details, from the presence of its part file ({@link getSceneDetailsPart}).
 *
 * @param scenePath - `.level` file of the scene, or null when none is chosen.
 * @returns Whether it holds details, or null without a scene and while the file is checked.
 */
export function useSceneDetails(scenePath: Nullable<string>): Nullable<boolean> {
  const [answer, setAnswer] = useState<Nullable<ISceneDetailsAnswer>>(null);

  useEffect(() => {
    if (!scenePath) {
      return;
    }

    let isCurrent: boolean = true;

    void isPathPresent(getSceneDetailsPart(scenePath)).then((hasDetails: boolean) => {
      if (isCurrent) {
        setAnswer({ scenePath, hasDetails });
      }
    });

    return () => {
      isCurrent = false;
    };
  }, [scenePath]);

  return answer !== null && answer.scenePath === scenePath ? answer.hasDetails : null;
}
