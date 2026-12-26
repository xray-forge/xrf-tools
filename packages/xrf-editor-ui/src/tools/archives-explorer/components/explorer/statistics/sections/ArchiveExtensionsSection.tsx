import { ArchiveExtensionUsage } from "@xrf/ipc/types/xrf-archive-stats";
import { Chip } from "@xrf/ui/badge";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { IStatBreakdownRow } from "@xrf/ui/stats";
import { ReactElement, useMemo } from "react";

import { IArchiveStatisticsView } from "@/tools/archives-explorer/components/explorer/statistics/archive-statistics-section";
import { ArchiveBreakdownSection } from "@/tools/archives-explorer/components/explorer/statistics/ArchiveBreakdownSection";

export interface IArchiveExtensionsSectionProps extends BaseComponentProps {
  extensions: Array<ArchiveExtensionUsage>;
  view: IArchiveStatisticsView;
}

/**
 * Section with the size of each file extension, spelled as on disk.
 */
export function ArchiveExtensionsSection({
  "data-testid": dataTestId = "archive-extensions-section",
  id,
  className,
  extensions,
  view,
}: IArchiveExtensionsSectionProps): ReactElement {
  const undeclaredSpelling = useMemo(
    () => <Chip className={"h-4"} label={"unknown"} size={"small"} color={"warning"} variant={"outlined"} />,
    []
  );

  // The table recomputes its totals and order when this array changes identity.
  const rows: Array<IStatBreakdownRow> = useMemo(
    () =>
      extensions.map((usage: ArchiveExtensionUsage) => ({
        files: usage.measure.files,
        id: usage.extension ?? "",
        label: usage.extension ?? "(no extension)",
        // A file without an extension is not an unknown format.
        note: usage.extension !== null && !usage.isDeclared ? undeclaredSpelling : undefined,
        sizeReal: usage.measure.sizeReal,
      })),
    [extensions, undeclaredSpelling]
  );

  return (
    <ArchiveBreakdownSection
      data-testid={dataTestId}
      id={id}
      className={className}
      title={"Extensions"}
      description={
        "Every spelling found on disk. One marked unknown is a format the tooling does not declare, which is worth knowing about."
      }
      fact={`${extensions.length} spellings`}
      rows={rows}
      view={view}
    />
  );
}
