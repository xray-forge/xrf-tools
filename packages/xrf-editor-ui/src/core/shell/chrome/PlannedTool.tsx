import { useInjection } from "@wirestate/react";
import { Button } from "@xrf/ui/button";
import { EditorLayout } from "@xrf/ui/editor/layout";
import { ConstructionIcon } from "@xrf/ui/icons/construction";
import { EmptyState } from "@xrf/ui/layout/empty-state";
import { ReactElement, useCallback } from "react";

import { KeybindCommandsService } from "@/core/commands";
import { EditorToolbar } from "@/core/shell/chrome/EditorToolbar";
import { CLOSE_TOOL_KEYBIND_COMMAND } from "@/core/shell/commands";

interface IPlannedToolProps {
  /** Description of the planned tool, in the present tense. */
  description: string;
}

/**
 * Placeholder of a tool that is not built yet, with a button back to all tools.
 */
export function PlannedTool({ description }: IPlannedToolProps): ReactElement {
  const commandsService: KeybindCommandsService = useInjection(KeybindCommandsService);

  const onClose = useCallback(() => commandsService.execute(CLOSE_TOOL_KEYBIND_COMMAND), [commandsService]);

  return (
    <EditorLayout toolbar={<EditorToolbar />}>
      <EmptyState
        icon={<ConstructionIcon className={"text-text-secondary opacity-55"} />}
        title={"Not implemented yet"}
        description={description}
        action={
          <Button size={"small"} onClick={onClose}>
            Back to all tools
          </Button>
        }
      />
    </EditorLayout>
  );
}
