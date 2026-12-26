import { BaseComponentProps } from "@xrf/ui/element-types";
import { Alert } from "@xrf/ui/feedback";
import { Checkbox, FormControlLabel } from "@xrf/ui/form/control";
import { Stack } from "@xrf/ui/layout/stack";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, ReactNode } from "react";

interface IArchiveRunConfirmSummaryProps extends BaseComponentProps {
  /** Volumes of this set already in the output, which a run replaces only when forced; empty hides the question. */
  publishedVolumes: ReadonlyArray<string>;
  /** Warning about replacing the volumes, shown above the checkbox. */
  replaceWarning: ReactNode;
  /** Keys of the configured header that the volumes will not store; empty hides the notice. */
  unstoredHeaderKeys: ReadonlyArray<string>;
  isForced: boolean;
  onForceChange: (isForced: boolean) => void;
  /** Rows of the tool: what the run reads and writes, and how. */
  children: ReactNode;
}

/**
 * Summary of an archive run to confirm. It asks before replacing volumes of the same set.
 */
export function ArchiveRunConfirmSummary({
  "data-testid": dataTestId = "archive-run-confirm-summary",
  id,
  className,
  publishedVolumes,
  replaceWarning,
  unstoredHeaderKeys,
  isForced,
  onForceChange,
  children,
}: IArchiveRunConfirmSummaryProps): ReactElement {
  return (
    <Stack data-testid={dataTestId} id={id} className={className} spacing={1.5}>
      {children}

      {unstoredHeaderKeys.length ? (
        <Alert severity={"info"} variant={"outlined"}>
          {"An xrfdb volume keeps only where it mounts, so these header keys are not stored: "}
          <span className={"monospace"}>{unstoredHeaderKeys.join(", ")}</span>
        </Alert>
      ) : null}

      {publishedVolumes.length ? (
        <Alert severity={"warning"}>
          <Stack spacing={0.5}>
            <Typography variant={"body2"}>{replaceWarning}</Typography>

            <FormControlLabel
              control={
                <Checkbox size={"small"} checked={isForced} onChange={(event) => onForceChange(event.target.checked)} />
              }
              label={<Typography variant={"body2"}>Replace them</Typography>}
            />
          </Stack>
        </Alert>
      ) : null}
    </Stack>
  );
}
