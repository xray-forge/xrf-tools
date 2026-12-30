import { LtxSchemaEnumDescription, LtxSchemaFieldReport } from "@xrf/ipc/types/xrf-ltx-inspect";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { describeResolvedFieldOrigin } from "@/tools/configs-explorer/lib/resolved";

interface IConfigsSchemaFieldRowProps {
  field: LtxSchemaFieldReport;
}

/**
 * Row of one field: what its schema says of it, the value the section resolves it to with its origin, and its
 * problems.
 */
export function ConfigsSchemaFieldRow({ field }: IConfigsSchemaFieldRowProps): ReactElement {
  return (
    <div className={"flex min-w-0 flex-col gap-0.5"}>
      <div className={"flex min-w-0 flex-wrap items-baseline gap-1.5"}>
        <Typography
          className={cn("monospace wrap-anywhere", field.resolved ? "text-text-primary" : "text-text-disabled")}
          component={"span"}
          variant={"body2"}
        >
          {field.name}
        </Typography>

        {field.declared ? (
          <Typography className={"monospace text-text-secondary"} component={"span"} variant={"caption"}>
            {field.declared.dataType}
            {field.declared.isByPattern ? " (by pattern)" : field.declared.isOptional ? " (optional)" : ""}
          </Typography>
        ) : null}
      </div>

      {field.declared?.description ? (
        <Typography className={"wrap-anywhere text-text-secondary"} variant={"caption"}>
          {field.declared.description}
        </Typography>
      ) : null}

      {field.declared?.enumDescriptions.map(({ word, description }: LtxSchemaEnumDescription) => (
        <Typography
          key={word}
          className={cn(
            "wrap-anywhere",
            word === (field.resolved?.value ?? field.declared?.default) ? "text-text-primary" : "text-text-secondary"
          )}
          variant={"caption"}
        >
          <span className={"monospace"}>{word}</span>: {description}
        </Typography>
      ))}

      {field.resolved ? (
        <>
          <Typography className={"monospace wrap-anywhere"} variant={"body2"}>
            {field.resolved.value}
          </Typography>

          <Typography className={"wrap-anywhere text-text-secondary"} variant={"caption"}>
            {describeResolvedFieldOrigin(field.resolved.origin, false)}
          </Typography>
        </>
      ) : field.issues.length ? null : (
        <Typography className={"text-text-secondary"} variant={"caption"}>
          {typeof field.declared?.default === "string"
            ? `not supplied, ${field.declared.default} by default`
            : "not supplied"}
        </Typography>
      )}

      {field.issues.map((issue: string, index: number) => (
        <Typography key={index} className={"wrap-anywhere text-error"} variant={"caption"}>
          {issue}
        </Typography>
      ))}
    </div>
  );
}
