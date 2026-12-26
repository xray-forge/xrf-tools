import { ClassValue, default as clsx } from "clsx";
import { extendTailwindMerge } from "tailwind-merge";

/**
 * Class name merger that knows the custom scales of `tailwind.css`, so conflicts between them resolve.
 */
const merge = extendTailwindMerge({
  extend: {
    theme: {
      container: ["row", "reading", "reading-label", "content-state-description"],
      font: ["monospace"],
      leading: ["code", "panel"],
      radius: ["surface", "control"],
      spacing: [
        "tree-row",
        "tree-icon",
        "tree-gap",
        "code-line",
        "header",
        "dialog",
        "dialog-height",
        "panel-property",
        "panel-property-gap",
        "panel-content",
        "panel-section",
        "panel-section-gap",
        "popover",
        "popover-wide",
        "popover-label",
        "popover-readout",
        "content-state",
        "content-state-gap",
        "editor-action",
        "rail-button",
        "rail",
        "title-bar",
        "toolbar-slider",
        "status-bar",
      ],
      text: ["tree-icon", "content-state-icon", "badge", "panel-action-icon", "editor-action-icon"],
    },
  },
});

/**
 * Combines class names; the last one wins where two set the same property.
 *
 * @param values - Class name fragments; falsy values are skipped.
 * @returns The merged class list.
 */
export function cn(...values: Array<ClassValue>): string {
  return merge(clsx(values));
}
