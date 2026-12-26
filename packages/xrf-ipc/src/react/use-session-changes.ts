import { useInjection } from "@wirestate/react";
import { useEffect } from "react";

import { SessionChangesService } from "#/session/session-changes.service";

/**
 * Subscribes the window to committed changes.
 *
 * The subscription is never closed, since the backend drops it with the page.
 */
export function useSessionChanges(): void {
  const changes: SessionChangesService = useInjection(SessionChangesService);

  useEffect(() => {
    void changes.listen();
  }, [changes]);
}
