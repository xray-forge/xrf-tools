import { useInjection } from "@wirestate/react";
import { EMPTY_ARRAY } from "@xrf/collections";
import { SHELL_SESSION_TOOL } from "@xrf/ipc/session";
import { DependencyList, useEffect, useId, useMemo } from "react";

import { useCurrentTool } from "@/core/routing/current-tool.context";
import { IMenuContribution } from "@/core/shell/menu/lib";
import { IShellPanel } from "@/core/shell/panels/shell-panel";
import {
  IShellSlotValues,
  ShellContributionsService,
  TShellSlot,
  TShellSlots,
} from "@/core/shell/services/shell-contributions";
import { TShellStatusSegment } from "@/core/shell/status-bar/shell-status-segment";

import { ShellContributions, TShellContributionTool } from "./shell-contributions";

/**
 * Returns the contributions of one part of the shell.
 *
 * @param slot - Part of the shell.
 */
function useShellSlot<S extends TShellSlot>(slot: S): ShellContributions<IShellSlotValues[S]> {
  const slots: TShellSlots = useInjection(ShellContributionsService);

  return slots[slot];
}

/**
 * Returns the key the open tool contributes under: its id, or the shell's own key when no tool is open.
 */
export function useShellContributionTool(): TShellContributionTool {
  return useCurrentTool()?.id ?? SHELL_SESSION_TOOL;
}

/**
 * Contributions to one part of the shell, split into the shell's own and the open tool's.
 */
export interface IShellContributed<T> {
  /** Shell's own values, drawn in every tool and on the home screen. */
  shell: ReadonlyArray<T>;
  /** Open tool's values, empty on the home screen. */
  tool: ReadonlyArray<T>;
}

/**
 * Reads the contributions to one part of the shell for the open tool.
 *
 * @param slot - Part of the shell.
 * @returns The shell's own values and the open tool's, for the caller to order.
 */
export function useShellContributions<S extends TShellSlot>(slot: S): IShellContributed<IShellSlotValues[S]> {
  const contributions: ShellContributions<IShellSlotValues[S]> = useShellSlot(slot);
  const tool: TShellContributionTool = useShellContributionTool();

  return {
    shell: contributions.get(SHELL_SESSION_TOOL),
    tool: tool === SHELL_SESSION_TOOL ? EMPTY_ARRAY : contributions.get(tool),
  };
}

/**
 * Publishes values into one part of the shell while the caller is mounted.
 *
 * @param slot - Part of the shell.
 * @param tool - Tool the values belong to.
 * @param values - Values to publish, published again whenever the array changes.
 */
export function useShellContribution<S extends TShellSlot>(
  slot: S,
  tool: TShellContributionTool,
  values: ReadonlyArray<IShellSlotValues[S]>
): void {
  const contributions: ShellContributions<IShellSlotValues[S]> = useShellSlot(slot);
  const owner: string = useId();

  useEffect(() => contributions.publish(owner, tool, values), [contributions, owner, tool, values]);

  useEffect(() => () => contributions.release(owner), [contributions, owner]);
}

/**
 * Publishes panels for the open tool while the caller is mounted. Several owners may publish at once.
 *
 * @param createPanels - Creates the panels.
 * @param dependencies - Values the factory captures, checked at call sites by ESLint.
 */
export function useShellPanels(createPanels: () => Array<IShellPanel>, dependencies: DependencyList): void {
  const tool: TShellContributionTool = useShellContributionTool();

  // Call sites are checked as dependency-aware hooks by ESLint.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const panels: Array<IShellPanel> = useMemo(createPanels, dependencies);

  useShellContribution("panels", tool, panels);
}

/**
 * Publishes status segments for the open tool while the caller is mounted.
 *
 * @param segments - Current segments; ones that draw as before are not drawn again.
 */
export function useShellStatus(segments: ReadonlyArray<TShellStatusSegment>): void {
  const tool: TShellContributionTool = useShellContributionTool();

  useShellContribution("status", tool, segments);
}

/**
 * Publishes menu entries for the open tool while the caller is mounted. Several owners may publish into one section.
 *
 * @param createContributions - Creates the entries, grouped by section.
 * @param dependencies - Values the factory captures, checked at call sites by ESLint.
 */
export function useShellMenus(createContributions: () => Array<IMenuContribution>, dependencies: DependencyList): void {
  const tool: TShellContributionTool = useShellContributionTool();

  // Call sites are checked as dependency-aware hooks by ESLint.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const contributions: Array<IMenuContribution> = useMemo(createContributions, dependencies);

  useShellContribution("menus", tool, contributions);
}
