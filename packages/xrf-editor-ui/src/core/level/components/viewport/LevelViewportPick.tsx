import { useInjection } from "@wirestate/react";
import { XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { Maybe, Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ViewportOverlay } from "@xrf/ui/media/viewport-overlay";
import { ReactElement } from "react";

import { formatLevelPoint } from "@/core/level/lib/camera/level-camera";
import { getLevelObjectKind } from "@/core/level/lib/objects/level-object-kinds";
import { ELevelPick, TLevelPick } from "@/core/level/lib/pick/level-pick";
import { describeLevelSurface, toLevelSurfaceSummary } from "@/core/level/lib/surface/level-surface-summary";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelViewportService } from "@/core/level/services/level-viewport";

/**
 * Formats the sector, the shader table entry, and the mesh or impostor within the sector.
 */
function toSurfaceHeading(picked: Extract<TLevelPick, { kind: ELevelPick.SURFACE }>): string {
  const { sector, shaderId, mesh, place, isImpostor } = picked;
  const drawn: string = isImpostor ? ` · impostor ${place}` : mesh === null ? "" : ` · mesh ${mesh}, place ${place}`;

  return `sector ${sector} · entry ${shaderId}${drawn}`;
}

/**
 * Describes the entry's shader and base texture as the Surfaces panel does.
 */
function toSurfaceNaming(surfaces: ReadonlyArray<XraySurfaceDescriptor>, shaderId: number): string {
  const descriptor: Maybe<XraySurfaceDescriptor> = surfaces[shaderId];

  return descriptor ? describeLevelSurface(toLevelSurfaceSummary(descriptor, shaderId)) : "";
}

/**
 * Overlay describing the last pick in the viewport, with the picked point.
 *
 * A surface shows its sector and shader table entry; an object shows its name, section and visual.
 */
export function LevelViewportPick({
  "data-testid": dataTestId = "level-viewport-pick",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const viewportService: LevelViewportService = useInjection(LevelViewportService);
  const loadService: LevelLoadService = useInjection(LevelLoadService);

  const picked: Nullable<TLevelPick> = viewportService.picked;
  const surfaces: Nullable<ReadonlyArray<XraySurfaceDescriptor>> = loadService.surfaces.value;

  if (!picked) {
    return <></>;
  }

  return (
    <ViewportOverlay data-testid={dataTestId} id={id} className={className} corner={"bottom-left"}>
      {picked.kind === ELevelPick.OBJECT ? (
        <>
          <div>{`${picked.object.name} · ${picked.object.spawn?.section ?? getLevelObjectKind(picked.object.kind).label}`}</div>
          {picked.visual ? <div>{picked.visual}</div> : null}
        </>
      ) : (
        <>
          <div>{toSurfaceHeading(picked)}</div>
          <div>{toSurfaceNaming(surfaces ?? [], picked.shaderId)}</div>
        </>
      )}
      <div>{formatLevelPoint(picked.point)}</div>
    </ViewportOverlay>
  );
}
