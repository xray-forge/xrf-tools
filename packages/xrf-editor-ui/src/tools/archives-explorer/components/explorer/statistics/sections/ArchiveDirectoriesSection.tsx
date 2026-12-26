import { ArchiveDirectoryUsage } from "@xrf/ipc/types/xrf-archive-stats";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { IStatBreakdownRow } from "@xrf/ui/stats";
import { ReactElement, useMemo } from "react";

import { IArchiveStatisticsView } from "@/tools/archives-explorer/components/explorer/statistics/archive-statistics-section";
import { ArchiveBreakdownSection } from "@/tools/archives-explorer/components/explorer/statistics/ArchiveBreakdownSection";

export interface IArchiveDirectoriesSectionProps extends BaseComponentProps {
  directories: Array<ArchiveDirectoryUsage>;
  view: IArchiveStatisticsView;
}

/**
 * Section with the size of each top-level directory of the engine tree.
 */
export function ArchiveDirectoriesSection({
  "data-testid": dataTestId = "archive-directories-section",
  id,
  className,
  directories,
  view,
}: IArchiveDirectoriesSectionProps): ReactElement {
  const rows: Array<IStatBreakdownRow> = useMemo(
    () =>
      directories.map((usage: ArchiveDirectoryUsage) => ({
        files: usage.measure.files,
        id: usage.directory ?? "",
        // The trailing separator marks a directory.
        label: usage.directory ? `${usage.directory}\\` : "(tree root)",
        sizeReal: usage.measure.sizeReal,
      })),
    [directories]
  );

  return (
    <ArchiveBreakdownSection
      data-testid={dataTestId}
      id={id}
      className={className}
      title={"Folders"}
      description={"Grouped by the engine tree's own top level, one segment deep."}
      fact={`${directories.length} folders`}
      rows={rows}
      view={view}
    />
  );
}
