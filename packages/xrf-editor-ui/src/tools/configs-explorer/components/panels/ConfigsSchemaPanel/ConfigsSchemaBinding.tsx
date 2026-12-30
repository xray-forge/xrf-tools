import {
  ELtxSchemaBindingState,
  LtxSchemaBinding,
  LtxSchemaBindingState,
  LtxSectionSchemaReport,
} from "@xrf/ipc/types/xrf-ltx-inspect";
import { Nullable } from "@xrf/types";
import { Chip } from "@xrf/ui/badge";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { describeResolvedFieldOrigin } from "@/tools/configs-explorer/lib/resolved";

const SCHEMA_STATE_TITLES: Record<LtxSchemaBindingState, string> = {
  [ELtxSchemaBindingState.DECLARED]: "Declared by a schema file",
  [ELtxSchemaBindingState.UNDECLARED]: "No schema file declares this name",
  [ELtxSchemaBindingState.UNKNOWN]: "Not found, but a schema file does not read and may declare it",
};

interface IConfigsSchemaBindingProps {
  report: LtxSectionSchemaReport;
}

/**
 * Section name with the schema it takes, what that schema is for and where it comes from, and the problems of the
 * section as a whole.
 */
export function ConfigsSchemaBinding({ report }: IConfigsSchemaBindingProps): ReactElement {
  const schema: Nullable<LtxSchemaBinding> = report.schema;

  return (
    <div className={"flex flex-col items-start gap-1.5 p-3"}>
      <Typography className={"monospace wrap-anywhere"} variant={"subtitle2"}>
        [{report.section}]
      </Typography>

      {schema ? (
        <>
          <Chip
            size={"small"}
            variant={"outlined"}
            color={schema.state === ELtxSchemaBindingState.UNDECLARED ? "error" : "default"}
            label={schema.name}
            title={SCHEMA_STATE_TITLES[schema.state]}
          />

          {schema.description ? (
            <Typography className={"wrap-anywhere"} variant={"body2"}>
              {schema.description}
            </Typography>
          ) : null}

          {schema.state === ELtxSchemaBindingState.UNKNOWN ? (
            <Typography className={"text-text-secondary"} variant={"caption"}>
              Not checked: a schema file does not read and may declare this schema
            </Typography>
          ) : null}

          <Typography className={"wrap-anywhere text-text-secondary"} variant={"caption"}>
            {schema.origin ? `$schema ${describeResolvedFieldOrigin(schema.origin)}` : "taken by the section's name"}
          </Typography>
        </>
      ) : (
        <Chip size={"small"} variant={"outlined"} label={"no schema"} title={"This section takes no schema"} />
      )}

      {report.issues.map((issue: string, index: number) => (
        <Typography key={index} className={"wrap-anywhere text-error"} variant={"caption"}>
          {issue}
        </Typography>
      ))}
    </div>
  );
}
