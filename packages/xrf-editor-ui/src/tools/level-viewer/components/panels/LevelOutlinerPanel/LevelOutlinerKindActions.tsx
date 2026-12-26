import { LevelObjectKind, LevelObjectKindEntry } from "@xrf/ipc/types/xrf-level-presentation";
import { Nullable } from "@xrf/types";
import { EditorViewToggle } from "@xrf/ui/editor/view-toggle";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ViewInArIcon } from "@xrf/ui/icons/view-in-ar";
import { VisibilityIcon } from "@xrf/ui/icons/visibility";
import { VisibilityOffIcon } from "@xrf/ui/icons/visibility-off";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

import { ILevelHelperKindsChange } from "@/core/level/lib/objects/level-helper-options";
import {
  getLevelVisibleOption,
  ILevelVisibleOptionsChange,
  TLevelVisibleOption,
} from "@/core/level/lib/objects/level-object-visibility";

interface ILevelOutlinerKindActionsProps extends BaseComponentProps {
  /** Name of the row's kind or group, for the tooltips. */
  label: string;
  /** Kinds the row switches: one for a kind's row, all of a group's for a group's row. */
  kinds: ReadonlyArray<LevelObjectKindEntry>;
  /** Returns whether the kinds of a visibility option are drawn. */
  isVisible: (option: TLevelVisibleOption) => boolean;
  /** Returns whether the helpers of a kind are switched on. */
  isHelped: (kind: LevelObjectKind) => boolean;
  /** Whether helpers are drawn at all; the helper switch is disabled while they are not. */
  isHelpersShown: boolean;
  onVisibleChange: (change: ILevelVisibleOptionsChange) => void;
  onHelperChange: (change: ILevelHelperKindsChange) => void;
}

/**
 * Returns whether all, some or none of the flags are set.
 */
function toShare(flags: ReadonlyArray<boolean>): "all" | "some" | "none" {
  const on: number = flags.filter(Boolean).length;

  return on === flags.length ? "all" : on ? "some" : "none";
}

/**
 * Visibility and helper switches of a kind's or group's Outliner row.
 *
 * A switch is dimmed while only some of the kinds are on. A click turns all of them on, or off when all are on.
 */
export function LevelOutlinerKindActions({
  "data-testid": dataTestId = "level-outliner-kind-actions",
  id,
  className,
  label,
  kinds,
  isVisible,
  isHelped,
  isHelpersShown,
  onVisibleChange,
  onHelperChange,
}: ILevelOutlinerKindActionsProps): ReactElement {
  const options: Array<TLevelVisibleOption> = kinds
    .map((entry: LevelObjectKindEntry) => getLevelVisibleOption(entry.kind))
    .filter((option: Nullable<TLevelVisibleOption>): option is TLevelVisibleOption => option !== null);
  const visible = toShare(options.map(isVisible));
  const helped = toShare(kinds.map((entry: LevelObjectKindEntry) => isHelped(entry.kind)));
  const name: string = label.toLowerCase();

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex items-center", className)}>
      <EditorViewToggle
        data-testid={"level-outliner-helper-toggle"}
        className={cn(helped === "some" && "opacity-60")}
        label={`Helpers of ${name}`}
        description={
          helped === "none" ? `No ${name} helpers` : `${name} helpers ${helped === "some" ? "partly " : ""}drawn`
        }
        icon={<ViewInArIcon />}
        isOn={helped !== "none"}
        isDisabled={!isHelpersShown}
        unavailableTitle={"Helpers are off: turn them on with G"}
        onToggle={() =>
          onHelperChange({
            isOn: helped !== "all",
            kinds: kinds.map((entry: LevelObjectKindEntry) => entry.kind),
          })
        }
      />

      {options.length ? (
        <EditorViewToggle
          data-testid={"level-outliner-visible-toggle"}
          className={cn(visible === "some" && "opacity-60")}
          label={`Show ${name}`}
          description={visible === "none" ? `${label} hidden` : `${label} ${visible === "some" ? "partly " : ""}drawn`}
          icon={visible === "none" ? <VisibilityOffIcon /> : <VisibilityIcon />}
          isOn={visible !== "none"}
          onToggle={() => onVisibleChange({ isOn: visible !== "all", options })}
        />
      ) : null}
    </div>
  );
}
