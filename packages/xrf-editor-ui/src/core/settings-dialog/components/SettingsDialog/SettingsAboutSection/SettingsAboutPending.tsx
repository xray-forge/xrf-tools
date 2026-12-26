import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { Stack } from "@xrf/ui/layout/stack";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, useCallback } from "react";

import { SettingsAboutService } from "@/core/settings-dialog/services/settings-about";

interface ISettingsAboutPendingProps {
  /** Reason the read failed, or null while it runs. */
  error: Nullable<Error>;
  /** Text shown while the read runs. */
  label: string;
}

/**
 * Placeholder of an About section without data: a loading text, or the failure with a retry button.
 */
export function SettingsAboutPending({ error, label }: ISettingsAboutPendingProps): ReactElement {
  const aboutService: SettingsAboutService = useInjection(SettingsAboutService);

  const onRetry = useCallback(() => void aboutService.read(), [aboutService]);

  if (!error) {
    return <Typography variant={"caption"}>{label}</Typography>;
  }

  return (
    <Stack direction={"row"} spacing={1} className={"items-center"}>
      <Typography className={"text-error"} variant={"caption"}>
        Could not read: {error.message}
      </Typography>
      <Button size={"small"} variant={"text"} onClick={onRetry}>
        Retry
      </Button>
    </Stack>
  );
}
