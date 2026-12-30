import { formatCount } from "@xrf/format";
import { SceneHelperToolEntry } from "@xrf/ipc/types/xrf-editor-levels";
import { RenderHelperIcon } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";
import { EditorPopoverSwitchRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

import { LEVEL_KIND_ICONS } from "@/core/level/components/objects/LevelKindIcon";
import { SCENE_TOOL_LABELS } from "@/tools/xray-level-editor/lib/tools/scene-tools";

interface ILevelEditorHelperToolRowProps extends BaseComponentProps {
  /** Helper table entry of the tool. */
  entry: SceneHelperToolEntry;
  /** Number of the tool's objects in the scene that draw a helper. */
  count: number;
  isOn: boolean;
  isDisabled?: boolean;
  /** Reason the switch is disabled. */
  reason?: string;
  onChange: (isOn: boolean) => void;
}

/**
 * Row of the Show popover that switches one tool's helpers, with its icon or colour and the helper count.
 */
export function LevelEditorHelperToolRow({
  "data-testid": dataTestId = "level-editor-helper-tool-row",
  id,
  className,
  entry,
  count,
  isOn,
  isDisabled = false,
  reason,
  onChange,
}: ILevelEditorHelperToolRowProps): ReactElement {
  const Icon: Nullable<(typeof LEVEL_KIND_ICONS)[RenderHelperIcon]> = entry.icon ? LEVEL_KIND_ICONS[entry.icon] : null;
  const label: string = SCENE_TOOL_LABELS[entry.tool];

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex items-center gap-1.5", className)}>
      <EditorPopoverSwitchRow
        className={"min-w-0 flex-1"}
        label={label}
        description={isDisabled ? reason : `Draws the helpers of the scene's ${label.toLowerCase()}.`}
        isChecked={isOn}
        isDisabled={isDisabled}
        onChange={onChange}
      />

      {Icon ? (
        <Icon className={"shrink-0"} sx={{ color: entry.color, fontSize: 14 }} aria-hidden />
      ) : (
        <span aria-hidden className={"size-2.5 shrink-0 rounded-control"} style={{ backgroundColor: entry.color }} />
      )}

      <span className={"w-10 shrink-0 text-right text-xs text-text-secondary tabular-nums"}>{formatCount(count)}</span>
    </div>
  );
}
