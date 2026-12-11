import { ABSENT_VALUE } from "@xrf/format";
import { ExternParameterDescriptor } from "@xrf/ipc/types/xrf-externs";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { DetailSection } from "@xrf/ui/layout/detail-section";
import { Divider } from "@xrf/ui/layout/stack";
import { Table, TableBody, TableCell, TableHead, TableRow } from "@xrf/ui/table";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { TCallableExportDescriptor } from "@/tools/exports-explorer/lib/export-descriptors";

export interface ICallableExportDetailsProps extends BaseComponentProps {
  declaration: TCallableExportDescriptor;
}

export function CallableExportDetails({ declaration }: ICallableExportDetailsProps): ReactElement {
  return (
    <>
      <DetailSection title={"Parameters"}>
        {declaration.parameters.length ? (
          <Table size={"small"} aria-label={"Export parameters"}>
            <TableHead>
              <TableRow>
                <TableCell>Name</TableCell>
                <TableCell>Type</TableCell>
                <TableCell>Description</TableCell>
              </TableRow>
            </TableHead>

            <TableBody>
              {declaration.parameters.map((parameter: ExternParameterDescriptor) => (
                <TableRow key={parameter.name}>
                  <TableCell className={"monospace"}>
                    {parameter.name}
                    {parameter.isOptional ? "?" : ""}
                  </TableCell>

                  <TableCell className={"monospace wrap-anywhere"}>{parameter.typing}</TableCell>
                  <TableCell>{parameter.description ?? ABSENT_VALUE}</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        ) : (
          <Typography className={"text-text-secondary"} variant={"body2"}>
            No parameters.
          </Typography>
        )}
      </DetailSection>

      <Divider className={"my-5"} />

      <DetailSection title={"Returns"}>
        <Typography className={"monospace wrap-anywhere"} variant={"body2"}>
          {declaration.returns.typing}
        </Typography>

        {declaration.returns.description ? (
          <Typography className={"mt-1.5 whitespace-pre-wrap"} variant={"body2"}>
            {declaration.returns.description}
          </Typography>
        ) : null}
      </DetailSection>
    </>
  );
}
