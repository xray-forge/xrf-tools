import { LevelObjectKind, LevelObjectKindEntry } from "@xrf/ipc/types/xrf-level-presentation";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { CheckboxFormRow } from "@xrf/ui/form/checkbox-row";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

import {
  ILevelObjectGroupEntry,
  LEVEL_OBJECT_GROUPS,
  listLevelObjectGroupKinds,
} from "@/core/level/lib/objects/level-object-kinds";
import { ILevelMapAnnotationKindsChange } from "@/tools/level-viewer/lib/map/level-map-annotations";

/**
 * Object groups in layout order: those of several kinds first, then those of one.
 */
const ANNOTATION_GROUPS: ReadonlyArray<ILevelObjectGroupEntry> = [
  ...LEVEL_OBJECT_GROUPS.filter(({ group }) => listLevelObjectGroupKinds(group).length > 1),
  ...LEVEL_OBJECT_GROUPS.filter(({ group }) => listLevelObjectGroupKinds(group).length === 1),
];

interface ILevelViewerMapAnnotationKindsProps extends BaseComponentProps {
  /** Object kinds the annotations draw. */
  kinds: ReadonlyArray<LevelObjectKind>;
  onChange: (change: ILevelMapAnnotationKindsChange) => void;
}

/**
 * Checkboxes for the object kinds a map's annotations draw, by group.
 *
 * A group of several kinds has its own checkbox, mixed while only some of them are drawn.
 */
export function LevelViewerMapAnnotationKinds({
  "data-testid": dataTestId = "level-viewer-map-annotation-kinds",
  id,
  className,
  kinds,
  onChange,
}: ILevelViewerMapAnnotationKindsProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("grid grid-cols-4 gap-x-6", className)}>
      {ANNOTATION_GROUPS.map((group: ILevelObjectGroupEntry) => {
        const entries: Array<LevelObjectKindEntry> = listLevelObjectGroupKinds(group.group);
        const members: Array<LevelObjectKind> = entries.map((entry: LevelObjectKindEntry) => entry.kind);
        const drawn: number = members.filter((kind: LevelObjectKind) => kinds.includes(kind)).length;

        return (
          <div key={group.group}>
            {entries.length > 1 ? (
              <CheckboxFormRow
                label={group.label}
                isChecked={drawn === members.length}
                isIndeterminate={drawn > 0 && drawn < members.length}
                onChange={(isShown: boolean) => onChange({ isShown, kinds: members })}
              />
            ) : null}
            <div className={cn(entries.length > 1 && "pl-6")}>
              {entries.map((entry: LevelObjectKindEntry) => (
                <CheckboxFormRow
                  key={entry.kind}
                  label={entry.label}
                  isChecked={kinds.includes(entry.kind)}
                  onChange={(isShown: boolean) => onChange({ isShown, kinds: [entry.kind] })}
                />
              ))}
            </div>
          </div>
        );
      })}
    </div>
  );
}
