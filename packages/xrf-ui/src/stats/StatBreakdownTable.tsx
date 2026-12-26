import { formatBytes, formatCount } from "@xrf/format";
import { Nullable } from "@xrf/types";
import { ReactElement, ReactNode, useMemo } from "react";

import { BaseComponentProps } from "#/element-types";
import { cn } from "#/theme";
import { Typography } from "#/typography";

import { EStatMeasure } from "./stat-measure";
import { StatBar } from "./StatBar";

export interface IStatBreakdownRow {
  /** Identity of the row, passed to `onSelect`. */
  id: string;
  label: string;
  /** Note beside the label, such as a ratio, a mount kind or an unknown spelling. */
  note?: ReactNode;
  files: number;
  sizeReal: number;
}

export interface IStatBreakdownTableProps extends BaseComponentProps {
  rows: Array<IStatBreakdownRow>;
  /** Measurement that orders the rows, sizes the bars and takes the emphasis. */
  measure: EStatMeasure;
  /** Whether to keep the given row order instead of ordering by `measure`. */
  isPreordered?: boolean;
  /** Id of the selected row, for a selectable table. */
  selectedId?: Nullable<string>;
  /** Called with the id of the clicked row, also when it is already selected, so a second click can clear it. */
  onSelect?: (id: string) => void;
}

/**
 * Breakdown as rows with a label, a share bar, a file count and a size.
 */
export function StatBreakdownTable({
  "data-testid": dataTestId = "stat-breakdown-table",
  id,
  className,
  rows,
  measure,
  isPreordered = false,
  selectedId = null,
  onSelect,
}: IStatBreakdownTableProps): ReactElement {
  const totals: { files: number; sizeReal: number } = useMemo(
    () =>
      rows.reduce(
        (total: { files: number; sizeReal: number }, row: IStatBreakdownRow) => ({
          files: total.files + row.files,
          sizeReal: total.sizeReal + row.sizeReal,
        }),
        { files: 0, sizeReal: 0 }
      ),
    [rows]
  );

  const isBytes: boolean = measure === EStatMeasure.BYTES;

  const ordered: Array<IStatBreakdownRow> = useMemo(() => {
    if (isPreordered) {
      return rows;
    }

    // Sorts a copy, since the caller owns the rows. The label breaks ties, so equal rows keep a stable order.
    return [...rows].sort((first: IStatBreakdownRow, second: IStatBreakdownRow) => {
      const difference: number = isBytes ? second.sizeReal - first.sizeReal : second.files - first.files;

      return difference === 0 ? first.label.localeCompare(second.label) : difference;
    });
  }, [rows, isBytes, isPreordered]);

  return (
    <div data-testid={dataTestId} id={id} className={cn("grid gap-y-1", className)}>
      {ordered.map((row: IStatBreakdownRow) => (
        <div
          key={row.id}
          data-testid={"stat-breakdown-row"}
          aria-pressed={onSelect ? row.id === selectedId : undefined}
          className={cn(
            "grid grid-cols-[minmax(0,1fr)_auto_auto] items-center gap-x-3 rounded-surface p-1 aria-pressed:bg-action-selected aria-pressed:hover:bg-action-selected",
            onSelect && "cursor-pointer hover:bg-action-hover"
          )}
          role={onSelect ? "button" : undefined}
          onClick={onSelect ? () => onSelect(row.id) : undefined}
        >
          <div className={"min-w-0"}>
            <div className={"flex min-w-0 items-baseline gap-1.5"}>
              <Typography className={"monospace overflow-hidden text-ellipsis whitespace-nowrap"} variant={"body2"}>
                {row.label}
              </Typography>

              {row.note}
            </div>

            <StatBar
              value={isBytes ? row.sizeReal : row.files}
              total={isBytes ? totals.sizeReal : totals.files}
              label={`${row.label}: ${isBytes ? formatBytes(row.sizeReal) : `${row.files} files`}`}
            />
          </div>

          <Typography
            className={cn("w-18 text-right", isBytes ? "text-text-secondary" : "text-text-primary")}
            variant={"caption"}
          >
            {formatCount(row.files)}
          </Typography>

          <Typography
            className={cn("w-22.5 text-right", isBytes ? "text-text-primary" : "text-text-secondary")}
            variant={"caption"}
          >
            {formatBytes(row.sizeReal)}
          </Typography>
        </div>
      ))}
    </div>
  );
}
