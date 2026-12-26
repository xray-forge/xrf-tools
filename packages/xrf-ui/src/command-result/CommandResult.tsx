import { formatCount } from "@xrf/format";
import { ReactElement, ReactNode } from "react";

import { BaseComponentProps } from "#/element-types";
import { Divider } from "#/layout/stack";
import { cn } from "#/theme";
import { Typography } from "#/typography";

export type TCommandResultTone = "success" | "warning" | "error" | "info";

export interface ICommandResultStat {
  label: string;
  /** Measured value; a number is formatted as a count with `formatCount`. */
  value: ReactNode;
  tone?: TCommandResultTone;
}

const TONE_COLORS: Record<TCommandResultTone, string> = {
  success: "success.main",
  warning: "warning.main",
  error: "error.main",
  info: "text.primary",
};

/**
 * Returns the palette colour of a tone. A stopped run has no success to show, so it takes the neutral one.
 */
function getToneColor(tone: TCommandResultTone, isStopped: boolean): string {
  return TONE_COLORS[isStopped && tone === "success" ? "info" : tone];
}

interface ICommandResultProps extends BaseComponentProps {
  /** One sentence saying how the run went. */
  headline: string;
  tone: TCommandResultTone;
  /**
   * Whether the run was cancelled, so the result is partial. The headline must then claim no more than was done, and
   * nothing is shown in the success colour.
   */
  isStopped: boolean;
  stats: Array<ICommandResultStat>;
  /** Actions on the produced result, shown beside the headline. */
  actions?: ReactNode;
  children?: ReactNode;
}

/**
 * Result of a long-running command: a headline, stats and details, coloured from the palette by tone.
 */
export function CommandResult({
  "data-testid": dataTestId,
  id,
  className,
  headline,
  tone,
  isStopped,
  stats,
  actions,
  children,
}: ICommandResultProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("flex min-h-0 w-full grow flex-col", className)}>
      <div className={"flex items-center justify-between gap-4"}>
        <Typography variant={"subtitle2"} sx={{ color: getToneColor(tone, isStopped) }}>
          {headline}
        </Typography>

        {actions ? <div className={"flex shrink-0 gap-2"}>{actions}</div> : null}
      </div>

      <div className={"mt-2 flex flex-wrap gap-x-6 gap-y-1"}>
        {stats.map((stat: ICommandResultStat) => (
          <div key={stat.label} className={"flex items-baseline gap-1.5"}>
            <Typography
              variant={"body2"}
              sx={{ color: stat.tone ? getToneColor(stat.tone, isStopped) : "text.primary" }}
            >
              {typeof stat.value === "number" ? formatCount(stat.value) : stat.value}
            </Typography>

            <Typography className={"text-text-secondary"} variant={"caption"}>
              {stat.label}
            </Typography>
          </div>
        ))}
      </div>

      {children ? (
        <>
          <Divider className={"my-4"} />
          <div className={"flex min-h-0 grow flex-col"}>{children}</div>
        </>
      ) : null}
    </div>
  );
}
