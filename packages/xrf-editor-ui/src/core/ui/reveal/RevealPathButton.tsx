import { systemCommands } from "@xrf/ipc/commands/system";
import { Logger } from "@xrf/logging";
import { useLogger } from "@xrf/logging/react";
import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { FolderOpenIcon } from "@xrf/ui/icons/folder-open";
import { ReactElement, useCallback, useState } from "react";

import { ENotificationSeverity, TEmitNotification, useEmitNotification } from "@/core/notifications/lib";
import { EToolId } from "@/core/routing/tool";

interface IRevealPathButtonProps extends BaseComponentProps {
  /** Tool named as the source of a failure notification. */
  tool: EToolId;
  /** Path to show; the button is disabled without one. */
  path: Nullable<string>;
  label?: string;
  isDisabled?: boolean;
}

/**
 * Button that shows a produced path in the desktop's file manager.
 */
export function RevealPathButton({
  "data-testid": dataTestId = "reveal-path-button",
  id,
  className,
  tool,
  path,
  label = "Show in file manager",
  isDisabled,
}: IRevealPathButtonProps): ReactElement {
  const notify: TEmitNotification = useEmitNotification();
  const log: Logger = useLogger(__MODULE_NAME__);

  const [isRevealing, setIsRevealing] = useState<boolean>(false);

  const onReveal = useCallback(async () => {
    if (!path) {
      return;
    }

    try {
      setIsRevealing(true);

      await systemCommands.revealPath(path);

      log.info("Path revealed in file manager:", path);
    } catch (error: unknown) {
      log.error("Failed to reveal path in file manager:", path, error);

      // Notified rather than thrown, because the command that produced the path still succeeded.
      notify({
        details: `${path}\n${String(error)}`,
        severity: ENotificationSeverity.ERROR,
        source: tool,
        title: "Could not open the file manager",
      });
    } finally {
      setIsRevealing(false);
    }
  }, [tool, log, notify, path]);

  return (
    <Button
      data-testid={dataTestId}
      id={id}
      className={className}
      size={"small"}
      variant={"text"}
      disabled={isDisabled || isRevealing || !path}
      startIcon={<FolderOpenIcon fontSize={"small"} />}
      onClick={() => void onReveal()}
    >
      {label}
    </Button>
  );
}
