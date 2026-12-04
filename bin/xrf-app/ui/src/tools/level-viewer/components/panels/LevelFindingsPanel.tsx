import { useInjection } from "@wirestate/react";
import { XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material";
import { Nullable } from "@xrf/types";
import { IEditorFinding } from "@xrf/ui/editor/findings";
import { EditorPanelEmpty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useMemo } from "react";

import { describeLevelResidentWait } from "@/core/level/lib/load/level-resident-wait";
import { EMPTY_LEVEL_RESIDENT, ILevelResident } from "@/core/level/lib/render/level-resident";
import { ILevelSpawnReport } from "@/core/level/lib/spawn/level-spawn-report";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelResidencyService } from "@/core/level/services/level-residency";
import { EditorFindingsPanel } from "@/core/shell/chrome/EditorFindingsPanel";
import { EditorPanel } from "@/core/shell/chrome/EditorPanel";
import { listLevelFindings } from "@/tools/level-viewer/lib/findings/level-findings";

/**
 * Everything the viewer could not draw the way the level asked for it; what the renderer could not draw is said once
 * the level is resident, and the panel says so until then rather than calling the level clean.
 */
export function LevelFindingsPanel({
  "data-testid": dataTestId = "level-problems-panel",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const loadService: LevelLoadService = useInjection(LevelLoadService);
  const residencyService: LevelResidencyService = useInjection(LevelResidencyService);

  const surfaces: Nullable<ReadonlyArray<XraySurfaceDescriptor>> = loadService.surfaces.value;
  const spawn: ILevelSpawnReport = loadService.spawnReport;
  const resident: ILevelResident = residencyService.resident.value ?? EMPTY_LEVEL_RESIDENT;

  const findings: Array<IEditorFinding> = useMemo(
    () =>
      listLevelFindings({
        models: resident.findings.models,
        sectors: resident.findings.sectors,
        skipped: resident.findings.skipped,
        spawn,
        surfaces: surfaces ?? [],
        textures: resident.textures.findings,
      }),
    [resident, surfaces, spawn]
  );

  if (!loadService.level.value) {
    return (
      <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Problems"}>
        <EditorPanelEmpty label={"No level open. Open one to see what it could not be drawn from."} />
      </EditorPanel>
    );
  }

  return (
    <EditorFindingsPanel
      data-testid={dataTestId}
      id={id}
      className={className}
      findings={findings}
      status={describeLevelResidentWait(residencyService.resident.state, "what it could not draw")}
      emptyDescription={
        "Everything this level names was read: its textures, shader entries, sectors' drawables and spawned visuals."
      }
    />
  );
}
