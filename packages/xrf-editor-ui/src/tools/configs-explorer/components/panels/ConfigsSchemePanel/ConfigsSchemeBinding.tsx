import { LtxSectionSchemeReport } from "@xrf/ipc/types/xrf-ltx-inspect";
import { Chip } from "@xrf/ui/badge";
import { Stack } from "@xrf/ui/layout/stack";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

interface IConfigsSchemeBindingProps {
  report: LtxSectionSchemeReport;
}

/**
 * Section name with its scheme, the section the binding is inherited from, and whether the scheme is strict.
 */
export function ConfigsSchemeBinding({ report }: IConfigsSchemeBindingProps): ReactElement {
  return (
    <div className={"flex flex-col gap-1.5 p-3"}>
      <Typography className={"monospace wrap-anywhere"} variant={"subtitle2"}>
        [{report.section}]
      </Typography>

      <Stack className={"flex-wrap gap-1"} direction={"row"}>
        {report.scheme ? (
          <Chip
            size={"small"}
            variant={"outlined"}
            color={report.isDeclared ? "default" : "error"}
            label={report.scheme}
            title={report.isDeclared ? "Declared by a scheme file" : "No scheme file declares this name"}
          />
        ) : (
          <Chip size={"small"} variant={"outlined"} label={"no scheme"} title={"This section binds no scheme"} />
        )}

        {report.inheritedFrom ? (
          <Chip
            size={"small"}
            variant={"outlined"}
            label={`inherited from ${report.inheritedFrom}`}
            title={"The binding is written in that section, not in this one"}
          />
        ) : null}

        {report.isStrict ? (
          <Chip
            size={"small"}
            variant={"outlined"}
            label={"strict"}
            title={"Refuses fields it does not declare, and demands the ones it does not mark optional"}
          />
        ) : null}
      </Stack>
    </div>
  );
}
