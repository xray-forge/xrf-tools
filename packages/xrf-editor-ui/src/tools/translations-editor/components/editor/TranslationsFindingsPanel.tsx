import { TranslationFinding } from "@xrf/ipc/types/xrf-translation";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { EditorFindingsPanel } from "@/core/shell/chrome/EditorFindingsPanel";

export interface ITranslationsFindingsPanelProps extends BaseComponentProps {
  findings: ReadonlyArray<TranslationFinding>;
}

/**
 * Panel of the findings made while reading the project.
 */
export function TranslationsFindingsPanel({
  "data-testid": dataTestId = "translations-editor-problems-panel",
  id,
  className,
  findings,
}: ITranslationsFindingsPanelProps): ReactElement {
  return (
    <EditorFindingsPanel
      data-testid={dataTestId}
      id={id}
      className={className}
      findings={findings}
      rulePrefix={"translations."}
      emptyDescription={"Every file in this project read cleanly."}
    />
  );
}
