import { formatCount, formatDuration } from "@xrf/format";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { EquipmentSpritePackResult } from "@xrf/ipc/types/xrf-sprite";
import { CommandResult } from "@xrf/ui/command-result";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

interface IEquipmentPackResultProps extends BaseComponentProps {
  result: EquipmentSpritePackResult;
}

/**
 * Result of a pack: the icons drawn, those without an image, and the sheet's size.
 */
export function EquipmentPackResult({
  "data-testid": dataTestId = "equipment-pack-result",
  id,
  className,
  result,
}: IEquipmentPackResultProps): ReactElement {
  // The sheet is written once at the end, so a cancelled pack wrote nothing.
  if (result.outcome === EJobOutcome.CANCELLED) {
    return (
      <CommandResult
        data-testid={dataTestId}
        id={id}
        className={className}
        headline={"Stopped before writing. The sprite was left unchanged."}
        tone={"info"}
        isStopped={true}
        stats={[{ label: "elapsed", value: formatDuration(result.duration) }]}
      />
    );
  }

  return (
    <CommandResult
      data-testid={dataTestId}
      id={id}
      className={className}
      headline={
        result.skippedCount
          ? `Packed ${formatCount(result.packedCount)} icon(s), ${formatCount(result.skippedCount)} without an image`
          : `Packed ${formatCount(result.packedCount)} icon(s)`
      }
      tone={result.skippedCount ? "warning" : "success"}
      isStopped={false}
      stats={[
        { label: "packed", value: result.packedCount },
        { label: "skipped", value: result.skippedCount, tone: result.skippedCount ? "warning" : undefined },
        { label: "sprite", value: `${result.savedWidth} × ${result.savedHeight}` },
        { label: "elapsed", value: formatDuration(result.duration) },
      ]}
    />
  );
}
