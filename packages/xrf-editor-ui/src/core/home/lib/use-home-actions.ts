import { useCallback } from "react";

import { IToolDescriptor } from "@/core/routing/tool";

export interface IHomeActions {
  onWarm: () => void;
  onClick: () => void;
}

/**
 * Creates the hover, focus and click handlers that cards and rows share.
 *
 * @param tool - Tool to preload and open.
 * @param onOpen - Opens the tool.
 */
export function useHomeActions(tool: IToolDescriptor, onOpen: (tool: IToolDescriptor) => void): IHomeActions {
  const onWarm = useCallback((): void => {
    void tool.preload?.();
  }, [tool]);

  const onClick = useCallback((): void => {
    onOpen(tool);
  }, [tool, onOpen]);

  return { onWarm, onClick };
}
