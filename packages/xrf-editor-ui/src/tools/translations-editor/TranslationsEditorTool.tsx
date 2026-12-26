import { useInjection } from "@wirestate/react";
import { ReactElement } from "react";

import { SessionTool } from "@/core/session/components/SessionTool";

import { TranslationsEditorOpenForm } from "./components/TranslationsEditorOpenForm";
import { TranslationsEditorWorkspace } from "./components/TranslationsEditorWorkspace";
import { TranslationsService } from "./services/translations";

/**
 * Translations editor: the open form until a project is open, then the workspace.
 */
export function TranslationsEditorTool(): ReactElement {
  const translationsService: TranslationsService = useInjection(TranslationsService);

  return (
    <SessionTool
      root={translationsService.project}
      openForm={<TranslationsEditorOpenForm />}
      workspace={<TranslationsEditorWorkspace />}
    />
  );
}
