import { useCallback } from "react";
import { NavigateFunction, useLocation, useNavigate } from "react-router-dom";

export type TChunkTabChange = (event: unknown, value: string) => void;

/**
 * Reads the active tab of a chunk from the route.
 *
 * @param basePath - Route prefix of the chunk's tabs.
 * @param tabs - Valid route segments of the chunk.
 * @param fallback - Tab used when the route ends in no valid segment.
 * @returns The active tab, and a handler that navigates to another.
 */
export function useChunkTab(basePath: string, tabs: Array<string>, fallback: string): [string, TChunkTabChange] {
  const navigate: NavigateFunction = useNavigate();

  const { pathname } = useLocation();

  const segment: string = pathname.split("/").filter(Boolean).pop() ?? "";
  const activeTab: string = tabs.includes(segment) ? segment : fallback;

  const onChangeTab: TChunkTabChange = useCallback(
    (_: unknown, value: string) => navigate(`${basePath}/${value}`, { replace: true }),
    [basePath, navigate]
  );

  return [activeTab, onChangeTab];
}
