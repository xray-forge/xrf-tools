import { LtxSchemeFieldReport } from "@xrf/ipc/types/xrf-ltx-inspect";
import { Chip } from "@xrf/ui/badge";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { describeResolvedFieldOrigin } from "@/tools/configs-explorer/lib/resolved";

interface IConfigsSchemeFieldRowProps {
  field: LtxSchemeFieldReport;
  /** Whether a declared scheme judges the section. */
  isJudged: boolean;
  /** Whether the scheme is strict, so a field it does not declare is a finding. */
  isStrict: boolean;
}

/**
 * Row of one field: the type its scheme declares, and the value the section resolves it to with its origin.
 */
export function ConfigsSchemeFieldRow({ field, isJudged, isStrict }: IConfigsSchemeFieldRowProps): ReactElement {
  const isMissing: boolean = !field.resolved;
  const isRequired: boolean = !!field.declared && !field.declared.isOptional;

  return (
    <div className={"flex min-w-0 flex-col gap-0.5"}>
      <div className={"flex min-w-0 flex-wrap items-baseline gap-1.5"}>
        <Typography
          className={cn("monospace wrap-anywhere", isMissing ? "text-text-disabled" : "text-text-primary")}
          component={"span"}
          variant={"body2"}
        >
          {field.name}
        </Typography>

        {field.declared ? (
          <Typography className={"monospace text-text-secondary"} component={"span"} variant={"caption"}>
            {field.declared.dataType}
            {field.declared.isArray ? "[]" : ""}
            {field.declared.isOptional ? "?" : ""}
            {field.declared.isAny ? " (*)" : ""}
          </Typography>
        ) : isJudged ? (
          <Chip
            size={"small"}
            variant={"outlined"}
            color={isStrict ? "error" : "default"}
            label={"undeclared"}
            title={
              isStrict
                ? "This scheme is strict, so a field it does not declare is a finding"
                : "The scheme does not name this field, and does not refuse it either"
            }
          />
        ) : null}
      </div>

      {field.resolved ? (
        <>
          <Typography className={"monospace wrap-anywhere"} variant={"body2"}>
            {field.resolved.value}
          </Typography>

          <Typography className={"wrap-anywhere text-text-secondary"} variant={"caption"}>
            {describeResolvedFieldOrigin(field.resolved.origin, false)}
          </Typography>
        </>
      ) : (
        <Typography className={isRequired ? "text-error" : "text-text-secondary"} variant={"caption"}>
          {isRequired ? "required, and not supplied" : "not supplied"}
        </Typography>
      )}
    </div>
  );
}
