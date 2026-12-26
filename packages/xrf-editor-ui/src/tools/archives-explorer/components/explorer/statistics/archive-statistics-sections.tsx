import { ArchiveStatistics } from "@xrf/ipc/types/xrf-archive-stats";
import { Nullable } from "@xrf/types";

import {
  defineArchiveStatisticsSection,
  EArchiveStatisticsSection,
  IArchiveStatisticsSection,
} from "./archive-statistics-section";
import { ArchiveCompressionSection } from "./sections/ArchiveCompressionSection";
import { ArchiveDirectoriesSection } from "./sections/ArchiveDirectoriesSection";
import { ArchiveExtensionsSection } from "./sections/ArchiveExtensionsSection";
import { ArchiveLargestSection } from "./sections/ArchiveLargestSection";
import { ArchiveOriginsSection } from "./sections/ArchiveOriginsSection";
import { ArchiveOverviewSection } from "./sections/ArchiveOverviewSection";
import { ArchiveSizesSection } from "./sections/ArchiveSizesSection";
import { ArchiveVolumesSection } from "./sections/ArchiveVolumesSection";

/**
 * Every section of the dialog, in list order.
 */
export const ARCHIVE_STATISTICS_SECTIONS: ReadonlyArray<IArchiveStatisticsSection> = [
  defineArchiveStatisticsSection({
    id: EArchiveStatisticsSection.OVERVIEW,
    label: "Overview",
    select: (statistics: ArchiveStatistics) => statistics.overview,
    render: (overview) => <ArchiveOverviewSection overview={overview} />,
  }),
  defineArchiveStatisticsSection({
    id: EArchiveStatisticsSection.EXTENSIONS,
    label: "Extensions",
    select: (statistics: ArchiveStatistics) => statistics.extensions,
    render: (extensions, view) => <ArchiveExtensionsSection extensions={extensions} view={view} />,
  }),
  defineArchiveStatisticsSection({
    id: EArchiveStatisticsSection.DIRECTORIES,
    label: "Folders",
    select: (statistics: ArchiveStatistics) => statistics.directories,
    render: (directories, view) => <ArchiveDirectoriesSection directories={directories} view={view} />,
  }),
  defineArchiveStatisticsSection({
    id: EArchiveStatisticsSection.SIZES,
    label: "Sizes",
    select: (statistics: ArchiveStatistics) => statistics.sizes,
    render: (sizes, view) => <ArchiveSizesSection sizes={sizes} view={view} />,
  }),
  defineArchiveStatisticsSection({
    id: EArchiveStatisticsSection.LARGEST,
    label: "Largest files",
    select: (statistics: ArchiveStatistics) => statistics.largest,
    render: (largest, view) => <ArchiveLargestSection largest={largest} view={view} />,
  }),
  defineArchiveStatisticsSection({
    id: EArchiveStatisticsSection.COMPRESSION,
    label: "Compression",
    // Absent for a world, because a loose file has no stored size.
    select: (statistics: ArchiveStatistics) =>
      statistics.compression === null
        ? null
        : { compression: statistics.compression, extensions: statistics.extensions },
    render: (selected) => (
      <ArchiveCompressionSection compression={selected.compression} extensions={selected.extensions} />
    ),
  }),
  defineArchiveStatisticsSection({
    id: EArchiveStatisticsSection.VOLUMES,
    label: "Volumes",
    select: (statistics: ArchiveStatistics) => statistics.volumes,
    render: (volumes, view) => <ArchiveVolumesSection volumes={volumes} view={view} />,
  }),
  defineArchiveStatisticsSection({
    id: EArchiveStatisticsSection.ORIGINS,
    label: "Origins",
    // Absent for a volume set, whose merged name table does not record the copies it dropped.
    select: (statistics: ArchiveStatistics) => statistics.origins,
    render: (origins, view) => <ArchiveOriginsSection origins={origins} view={view} />,
  }),
];

/**
 * Lists the sections the open report has data for.
 *
 * @param statistics - Report of the open subject, or null before it is read.
 * @returns Sections in list order; empty without a report.
 */
export function listArchiveStatisticsSections(
  statistics: Nullable<ArchiveStatistics>
): ReadonlyArray<IArchiveStatisticsSection> {
  return statistics === null ? [] : ARCHIVE_STATISTICS_SECTIONS.filter((it) => it.isAnswerable(statistics));
}
