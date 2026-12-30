import { useInjection } from "@wirestate/react";
import { ReactElement } from "react";

import { SessionTool } from "@/core/session/components/SessionTool";
import { SpawnEditorService } from "@/tools/xray-spawn-editor/services/spawn-editor.service";

import { SpawnEditorOpenForm } from "./components/SpawnEditorOpenForm";
import { SpawnEditorWorkspace } from "./components/SpawnEditorWorkspace";

/**
 * Spawn editor, or its open form while no file is open.
 */
export function XraySpawnEditorTool(): ReactElement {
  const spawnEditorService: SpawnEditorService = useInjection(SpawnEditorService);

  return (
    <SessionTool
      root={spawnEditorService.file}
      openForm={<SpawnEditorOpenForm />}
      workspace={<SpawnEditorWorkspace />}
    />
  );
}
