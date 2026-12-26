import { saturate } from "@xrf/math";
import { ReactElement } from "react";

import { BaseComponentProps } from "#/element-types";
import { cn } from "#/theme";

export interface IStatBarProps extends BaseComponentProps {
  /** Value of this row, as a part of {@link total}. */
  value: number;
  /** Sum over all rows; zero draws an empty track. */
  total: number;
  /** Text for assistive technology. */
  label?: string;
}

/**
 * Bar showing one row's share of a total.
 */
export function StatBar({
  "data-testid": dataTestId = "stat-bar",
  id,
  className,
  value,
  total,
  label,
}: IStatBarProps): ReactElement {
  const share: number = total > 0 ? saturate(value / total) : 0;

  return (
    <div
      data-testid={dataTestId}
      id={id}
      className={cn("relative h-1.5 min-w-10 overflow-hidden rounded-surface bg-action-hover", className)}
      role={"img"}
      aria-label={label}
    >
      <div
        aria-hidden={true}
        className={"h-full bg-primary"}
        style={{ width: share > 0 ? `max(2px, ${(share * 100).toFixed(2)}%)` : 0 }}
      />
    </div>
  );
}
