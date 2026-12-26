import { useCallback } from "react";
import { NavigateFunction, useNavigate } from "react-router-dom";

import { EToolId, getToolRoute } from "@/core/routing/tool";
import { useRequestLeave } from "@/core/shell/lifecycle";
import { handOverPathFields, THandedOverPath } from "@/core/ui/form/hand-over-path-fields";

/**
 * Function that opens a tool with paths filled in, by field id; a field given null or no paths opens empty.
 */
export type THandOverPaths = (tool: EToolId, fields: Readonly<Record<string, THandedOverPath>>) => void;

/**
 * Returns a function that opens another tool with its path fields filled, such as from a scene to its build.
 *
 * It leaves the open tool as the back action does, so running work blocks it and unsaved edits prompt first. The paths
 * are stored only once the tool is left, so a refused leave keeps the other tool's remembered paths.
 */
export function useHandOverPaths(): THandOverPaths {
  const navigate: NavigateFunction = useNavigate();
  const requestLeave: (leave: () => void) => void = useRequestLeave();

  return useCallback(
    (tool: EToolId, fields: Readonly<Record<string, THandedOverPath>>): void => {
      requestLeave(() => {
        handOverPathFields(tool, fields);
        navigate(getToolRoute(tool), { replace: true });
      });
    },
    [navigate, requestLeave]
  );
}
