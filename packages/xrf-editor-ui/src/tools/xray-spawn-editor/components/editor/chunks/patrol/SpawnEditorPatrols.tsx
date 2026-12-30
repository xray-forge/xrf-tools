import { useInjection } from "@wirestate/react";
import { SpawnPatrolsChunk } from "@xrf/ipc/types/xray-spawn";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Tab, Tabs } from "@xrf/ui/tabs";
import { ReactElement } from "react";

import { SpawnChunkView } from "@/tools/xray-spawn-editor/components/editor/chunks/SpawnChunkView";
import { TChunkTabChange, useChunkTab } from "@/tools/xray-spawn-editor/components/editor/chunks/use-chunk-tab";
import { SpawnEditorService } from "@/tools/xray-spawn-editor/services/spawn-editor.service";

import { SpawnEditorPatrolLinksTable } from "./SpawnEditorPatrolLinksTable";
import { SpawnEditorPatrolPointsTable } from "./SpawnEditorPatrolPointsTable";
import { SpawnEditorPatrolsTable } from "./SpawnEditorPatrolsTable";

const BASE_PATH: string = "/xray-spawn-editor/patrols";
const TABS: Array<string> = ["patrols", "points", "links"];

export function SpawnEditorPatrols({
  "data-testid": dataTestId = "spawn-editor-patrols",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const spawnEditorService: SpawnEditorService = useInjection(SpawnEditorService);

  const [activeTab, onChangeTab]: [string, TChunkTabChange] = useChunkTab(BASE_PATH, TABS, "patrols");

  return (
    <SpawnChunkView<SpawnPatrolsChunk>
      data-testid={dataTestId}
      id={id}
      className={className}
      chunk={spawnEditorService.chunks.patrols}
      render={(chunk: SpawnPatrolsChunk) => (
        <>
          <Tabs className={"mb-2 shrink-0"} value={activeTab} onChange={onChangeTab}>
            <Tab value={"patrols"} label={"Patrols"} />
            <Tab value={"points"} label={"Points"} />
            <Tab value={"links"} label={"Links"} />
          </Tabs>

          <div className={"flex min-h-0 grow"}>
            {activeTab === "points" ? <SpawnEditorPatrolPointsTable patrols={chunk.patrols} /> : null}
            {activeTab === "links" ? <SpawnEditorPatrolLinksTable patrols={chunk.patrols} /> : null}
            {activeTab === "patrols" ? <SpawnEditorPatrolsTable patrols={chunk.patrols} /> : null}
          </div>
        </>
      )}
      onLoad={spawnEditorService.loadPatrols}
    />
  );
}
