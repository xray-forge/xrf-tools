import { useInjection } from "@wirestate/react";
import { LtxSchemaFieldReport, LtxSectionSchemaReport } from "@xrf/ipc/types/xrf-ltx-inspect";
import { Nullable } from "@xrf/types";
import { EditorPanelEmpty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { DelayedProgress } from "@xrf/ui/layout/delayed-progress";
import { ErrorState } from "@xrf/ui/layout/error-state";
import { Divider } from "@xrf/ui/layout/stack";
import { ReactElement, useEffect } from "react";

import { EditorPanel } from "@/core/shell/chrome/EditorPanel";
import { ConfigsSchemaBinding } from "@/tools/configs-explorer/components/panels/ConfigsSchemaPanel/ConfigsSchemaBinding";
import { ConfigsSchemaFieldRow } from "@/tools/configs-explorer/components/panels/ConfigsSchemaPanel/ConfigsSchemaFieldRow";
import { ConfigsDocumentService } from "@/tools/configs-explorer/services/configs-document";
import { ConfigsSchemaService } from "@/tools/configs-explorer/services/configs-schema";

/**
 * Panel of the schema that judges the selected section, and of the section's fields against it.
 */
export function ConfigsSchemaPanel({
  "data-testid": dataTestId = "configs-schema-panel",
}: BaseComponentProps): ReactElement {
  const documentService: ConfigsDocumentService = useInjection(ConfigsDocumentService);
  const schemaService: ConfigsSchemaService = useInjection(ConfigsSchemaService);

  const entry: Nullable<string> = documentService.entry;
  const selected: Nullable<string> = documentService.selectedSection;

  useEffect(() => {
    if (entry && selected) {
      void schemaService.read(entry, selected);
    } else {
      schemaService.clear();
    }
  }, [entry, schemaService, selected]);

  if (schemaService.report.isFailed) {
    return (
      <ErrorState
        data-testid={dataTestId}
        title={"Cannot explain this section"}
        description={schemaService.report.error?.message ?? "The read failed."}
        onRetry={() => void (entry && selected && schemaService.read(entry, selected))}
      />
    );
  }

  if (!selected || !entry) {
    return (
      <EditorPanel data-testid={dataTestId} title={"Schema"}>
        <EditorPanelEmpty
          label={
            entry
              ? "Pick a section to see what it is judged by."
              : "Nothing resolves this config, so its sections take no schema."
          }
        />
      </EditorPanel>
    );
  }

  if (schemaService.report.isLoading) {
    return <DelayedProgress data-testid={dataTestId} />;
  }

  const report: Nullable<LtxSectionSchemaReport> = schemaService.report.value;

  if (!report) {
    return (
      <EditorPanel data-testid={dataTestId} title={"Schema"}>
        <EditorPanelEmpty label={`${selected} is not a section of ${entry}.`} />
      </EditorPanel>
    );
  }

  return (
    <EditorPanel data-testid={dataTestId} title={"Schema"}>
      <ConfigsSchemaBinding report={report} />

      <Divider />

      {report.fields.length ? (
        <div data-testid={"configs-schema-fields"} className={"flex flex-col gap-2 p-3"}>
          {report.fields.map((field: LtxSchemaFieldReport) => (
            <ConfigsSchemaFieldRow key={field.name} field={field} />
          ))}
        </div>
      ) : (
        <EditorPanelEmpty label={"This section holds no fields."} />
      )}
    </EditorPanel>
  );
}
