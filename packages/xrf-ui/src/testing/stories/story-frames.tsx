import type { Decorator } from "@storybook/react-vite";
import { ReactElement } from "react";

import { PANEL } from "#/theme";

/**
 * Wraps a form row or short block in a column of the application's reading width.
 */
export function withReadingColumn(...[Story]: Parameters<Decorator>): ReactElement {
  return (
    <div className={"max-w-reading"}>
      <Story />
    </div>
  );
}

/**
 * Wraps the story in a bordered card at the reading width, as an open file's view in the workspace.
 */
export function withReadingCard(...[Story]: Parameters<Decorator>): ReactElement {
  return (
    <div className={"max-w-reading rounded-surface border border-divider surface-content"}>
      <Story />
    </div>
  );
}

/**
 * Wraps a listing that grows to fill its container in a pane of fixed height.
 */
export function withListingPane(...[Story]: Parameters<Decorator>): ReactElement {
  return (
    <div className={"flex h-140 max-w-full"}>
      <Story />
    </div>
  );
}

/**
 * Wraps the story in a slot of one tile's width, as on the home and picker screens.
 */
export function withTileSlot(...[Story]: Parameters<Decorator>): ReactElement {
  return (
    <div className={"w-72"}>
      <Story />
    </div>
  );
}

/**
 * Leaves room above and beside a small subject for its tooltip or popper.
 */
export function withOverlayRoom(...[Story]: Parameters<Decorator>): ReactElement {
  return (
    <div className={"px-24 pt-16"}>
      <Story />
    </div>
  );
}

/**
 * Wraps the story in the paper of a toolbar popover, at its fixed width.
 */
export function withPopoverSurface(...[Story]: Parameters<Decorator>): ReactElement {
  return (
    <div
      className={"flex w-popover flex-col gap-1 rounded-surface border border-divider bg-surface-overlay px-3 py-3"}
      style={{ boxShadow: "var(--xrf-shadow-overlay)" }}
    >
      <Story />
    </div>
  );
}

/**
 * Wraps the story in a docked panel's slot, at the panel's default width on the frame level.
 */
export function withPanelSlot(...[Story]: Parameters<Decorator>): ReactElement {
  return (
    <div className={"h-80 border border-divider surface-frame"} style={{ width: PANEL.defaultWidth }}>
      <Story />
    </div>
  );
}

/**
 * Wraps a picture or scene and its corner overlays in a viewport pane with its backdrop.
 */
export function withViewportPane(...[Story]: Parameters<Decorator>): ReactElement {
  return (
    <div className={"relative flex h-100 w-full max-w-full bg-viewport-backdrop"}>
      <Story />
    </div>
  );
}

/**
 * Wraps the story in a strip of the frame level, as for the actions of a toolbar or the caption.
 */
export function withFrameStrip(...[Story]: Parameters<Decorator>): ReactElement {
  return (
    <div className={"flex w-fit items-center gap-0.5 surface-frame p-1"}>
      <Story />
    </div>
  );
}
