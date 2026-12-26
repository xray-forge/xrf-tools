import { useInjection } from "@wirestate/react";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { Logger } from "@xrf/logging";
import { useLogger } from "@xrf/logging/react";
import { Nullable } from "@xrf/types";
import { FormatCommandResult, IFormatCommandNouns } from "@xrf/ui/command-result";
import { CheckboxFormRow } from "@xrf/ui/form/checkbox-row";
import { ReactElement, useCallback, useMemo, useState } from "react";

import { EToolId } from "@/core/routing/tool";
import { JobPickerForm } from "@/core/shell/chrome/JobPickerForm";
import { IPathField, PathFormRow, usePathField } from "@/core/ui/form";
import { TranslationsFormatterService } from "@/tools/translations-formatter/services/translations-formatter.service";

interface IFormatRequest {
  directory: string;
  /** Whether the run only reports and writes nothing. */
  isCheck: boolean;
}

/**
 * Names of the formatted items in the result.
 */
const TRANSLATIONS_FORMAT_NOUNS: IFormatCommandNouns = {
  column: "Source",
  everything: "translation sources",
  item: "source",
};

export function TranslationsFormatterTool(): ReactElement {
  const log: Logger = useLogger(__MODULE_NAME__);

  const formatterService: TranslationsFormatterService = useInjection(TranslationsFormatterService);

  const [isCheck, setIsCheck] = useState(true);

  // Read from the job, which survives a window reload, so the form is not shown idle over a running job.
  const isRunning: boolean = formatterService.operation.isRunning;

  const sources: IPathField = usePathField({
    tool: EToolId.TRANSLATIONS_FORMATTER,
    id: "sources",
    title: "Select translations sources",
    isDirectory: true,
    isDisabled: isRunning,
  });

  const request: Nullable<IFormatRequest> = useMemo(
    () => (sources.value ? { directory: sources.value, isCheck } : null),
    [isCheck, sources.value]
  );

  const onFormat = useCallback(
    async (submitted: IFormatRequest) => {
      log.info("Performing translations format command:", submitted.isCheck, submitted.directory);

      await formatterService.format(submitted.directory, submitted.isCheck);
    },
    [formatterService, log]
  );

  return (
    <JobPickerForm
      operation={formatterService.operation}
      request={request}
      isSubmitDisabled={!sources.isValid}
      title={isCheck ? "Check translations formatting" : "Format translation sources"}
      description={
        isCheck
          ? "Reports which sources are not normalized. Nothing is written."
          : "Rewrites every unformatted source in the directory in place."
      }
      submitLabel={isCheck ? "Check" : "Format"}
      renderResult={(result) => (
        <FormatCommandResult
          isCheck={isCheck}
          isStopped={result.outcome === EJobOutcome.CANCELLED}
          nouns={TRANSLATIONS_FORMAT_NOUNS}
          result={result}
        />
      )}
      onSubmit={onFormat}
    >
      <PathFormRow
        isDisabled={isRunning}
        label={"Translations directory"}
        description={"Directory of JSON translation sources to format"}
        field={sources}
      />

      <CheckboxFormRow
        label={"Check only"}
        description={"Report formatting differences without rewriting sources"}
        isChecked={isCheck}
        isDisabled={isRunning}
        onChange={setIsCheck}
      />
    </JobPickerForm>
  );
}
