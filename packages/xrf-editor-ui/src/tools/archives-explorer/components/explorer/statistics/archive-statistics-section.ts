import { ArchiveStatistics } from "@xrf/ipc/types/xrf-archive-stats";
import { Nullable } from "@xrf/types";
import { EStatMeasure } from "@xrf/ui/stats";
import { ReactElement } from "react";

/**
 * Id of a statistics section.
 */
export enum EArchiveStatisticsSection {
  OVERVIEW = "overview",
  EXTENSIONS = "extensions",
  DIRECTORIES = "directories",
  SIZES = "sizes",
  LARGEST = "largest",
  COMPRESSION = "compression",
  VOLUMES = "volumes",
  ORIGINS = "origins",
}

/**
 * View state that the dialog shares with every section.
 */
export interface IArchiveStatisticsView {
  /** Measurement that orders the rows and draws the bars. */
  measure: EStatMeasure;
  onMeasureChange: (measure: EStatMeasure) => void;
}

/**
 * Section of the statistics dialog.
 */
export interface IArchiveStatisticsSection {
  id: EArchiveStatisticsSection;
  label: string;
  /** Whether the report has the data of this section. */
  isAnswerable: (statistics: ArchiveStatistics) => boolean;
  render: (statistics: ArchiveStatistics, view: IArchiveStatisticsView) => Nullable<ReactElement>;
}

/**
 * Declares a section by the part of the report it needs.
 *
 * @param section - Declaration of the section.
 * @param section.id - Id the dialog selects the section by.
 * @param section.label - Name in the section list.
 * @param section.select - Part of the report the section shows, or null when the subject has none.
 * @param section.render - Renders that part.
 * @returns Section that takes the whole report.
 */
export function defineArchiveStatisticsSection<T>(section: {
  id: EArchiveStatisticsSection;
  label: string;
  select: (statistics: ArchiveStatistics) => Nullable<T>;
  render: (selected: T, view: IArchiveStatisticsView) => ReactElement;
}): IArchiveStatisticsSection {
  return {
    id: section.id,
    label: section.label,
    isAnswerable: (statistics: ArchiveStatistics) => section.select(statistics) !== null,
    render: (statistics: ArchiveStatistics, view: IArchiveStatisticsView) => {
      const selected: Nullable<T> = section.select(statistics);

      return selected === null ? null : section.render(selected, view);
    },
  };
}
