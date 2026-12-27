import { useInjection } from "@wirestate/react";
import { Logger } from "@xrf/logging";
import { useLogger } from "@xrf/logging/react";
import { Nullable } from "@xrf/types";
import { ReactElement, useCallback, useMemo, useState } from "react";

import { ConfigsDialectFormRow } from "@/core/ltx/components/ConfigsDialectFormRow";
import { EToolId } from "@/core/routing/tool";
import { JobPickerForm } from "@/core/shell/chrome/JobPickerForm";
import { IPathField, PathFormRow, usePathField } from "@/core/ui/form";
import { ConfigsVerifierService } from "@/tools/configs-verifier/services/configs-verifier.service";

import { ConfigsVerifyResult } from "./components/ConfigsVerifyResult";

interface IVerifyRequest {
  directory: string;
  isDltx: boolean;
}

export function ConfigsVerifierTool(): ReactElement {
  const log: Logger = useLogger(__MODULE_NAME__);

  const verifierService: ConfigsVerifierService = useInjection(ConfigsVerifierService);

  // Read from the job, which survives a window reload, so the form is not shown idle over a running job.
  const isRunning: boolean = verifierService.operation.isRunning;

  const configs: IPathField = usePathField({
    tool: EToolId.CONFIGS_VERIFIER,
    id: "directory",
    title: "Select configs directory",
    isDirectory: true,
    isDisabled: isRunning,
  });

  const [isDltx, setDltx] = useState<boolean>(false);

  const request: Nullable<IVerifyRequest> = useMemo(
    () => (configs.value ? { directory: configs.value, isDltx } : null),
    [configs.value, isDltx]
  );

  const onVerify = useCallback(
    async (submitted: IVerifyRequest) => {
      log.info("Verifying:", submitted);

      await verifierService.verify(submitted.directory, submitted.isDltx);
    },
    [log, verifierService]
  );

  return (
    <JobPickerForm
      operation={verifierService.operation}
      request={request}
      isSubmitDisabled={!configs.isValid}
      title={"Verify LTX configs"}
      description={"Checks every LTX file in the directory. Nothing is written."}
      submitLabel={"Verify"}
      renderResult={(result) => <ConfigsVerifyResult result={result} />}
      onSubmit={onVerify}
    >
      <PathFormRow
        isDisabled={isRunning}
        label={"Configs directory"}
        description={"Directory of LTX files to validate"}
        field={configs}
      />

      <ConfigsDialectFormRow isDltx={isDltx} isDisabled={isRunning} onChange={setDltx} />
    </JobPickerForm>
  );
}
