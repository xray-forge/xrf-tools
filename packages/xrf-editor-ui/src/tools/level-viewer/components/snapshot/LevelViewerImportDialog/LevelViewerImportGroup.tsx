import { formatCount } from "@xrf/format";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Checkbox } from "@xrf/ui/form/control";
import { Typography } from "@xrf/ui/typography";
import { ChangeEvent, ReactElement, useCallback, useMemo } from "react";

import { LevelViewerImportRow } from "@/tools/level-viewer/components/snapshot/LevelViewerImportDialog/LevelViewerImportRow";
import { ILevelViewerSnapshotEntry } from "@/tools/level-viewer/lib/snapshot/level-viewer-snapshot";

/**
 * Titles of view parts whose key does not read well as words.
 */
const GROUP_LABELS: Readonly<Record<string, string>> = {
  camera: "Camera",
  look: "Post-processing",
  options: "Toolbar",
  output: "Output",
  settings: "Renderer",
  weather: "Weather",
};

/**
 * Returns the title of a view part.
 *
 * @param group - Part key, such as `camera` or `settings.ambientOcclusion`.
 * @returns The fixed title, or the key of a renderer group in words.
 */
function toLevelViewerImportGroupLabel(group: string): string {
  const words: string = group
    .replace(/^settings\./, "")
    .replace(/([a-z0-9])([A-Z])/g, "$1 $2")
    .toLowerCase();

  return GROUP_LABELS[group] ?? `${words.charAt(0).toUpperCase()}${words.slice(1)}`;
}

export interface ILevelViewerImportGroupProps extends BaseComponentProps {
  group: string;
  /** Changed values of the part. */
  entries: ReadonlyArray<ILevelViewerSnapshotEntry>;
  /** Keys chosen to apply, across all parts. */
  chosen: ReadonlySet<string>;
  onToggle: (keys: ReadonlyArray<string>, isChosen: boolean) => void;
}

/**
 * Changed values of one view part, with a checkbox for all of them.
 */
export function LevelViewerImportGroup({
  "data-testid": dataTestId = "level-viewer-import-group",
  id,
  className,
  group,
  entries,
  chosen,
  onToggle,
}: ILevelViewerImportGroupProps): ReactElement {
  const label: string = toLevelViewerImportGroupLabel(group);
  const keys: Array<string> = useMemo(() => entries.map((it: ILevelViewerSnapshotEntry) => it.key), [entries]);
  const count: number = keys.filter((key: string) => chosen.has(key)).length;

  const onToggleAll = useCallback(
    (_: ChangeEvent<HTMLInputElement>, isChecked: boolean): void => onToggle(keys, isChecked),
    [onToggle, keys]
  );

  const onToggleEntry = useCallback((key: string, isChosen: boolean): void => onToggle([key], isChosen), [onToggle]);

  return (
    <section data-testid={dataTestId} id={id} className={className} aria-label={label}>
      <div className={"grid grid-cols-[1.75rem_minmax(0,1fr)_auto] items-center gap-x-2 pt-2 pb-0.5"}>
        <Checkbox
          className={"p-0.5"}
          size={"small"}
          checked={count === keys.length}
          indeterminate={count > 0 && count < keys.length}
          slotProps={{ input: { "aria-label": `Apply ${label}` } }}
          onChange={onToggleAll}
        />

        <Typography variant={"subtitle2"}>{label}</Typography>

        <Typography className={"text-text-secondary"} variant={"caption"}>
          {`${formatCount(count)} of ${formatCount(keys.length)}`}
        </Typography>
      </div>

      {entries.map((entry: ILevelViewerSnapshotEntry) => (
        <LevelViewerImportRow key={entry.key} entry={entry} isChosen={chosen.has(entry.key)} onToggle={onToggleEntry} />
      ))}
    </section>
  );
}
