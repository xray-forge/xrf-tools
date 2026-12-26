import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { useEffect } from "react";

import { TConfigsReveal } from "@/tools/configs-explorer/lib/reveal";
import { ConfigsDocumentService } from "@/tools/configs-explorer/services/configs-document";

/**
 * Returns the reveal a panel requested, for one render, then clears it.
 *
 * @returns Place to reveal on this render, or null when none was requested.
 */
export function useRevealed(): Nullable<TConfigsReveal> {
  const documentService: ConfigsDocumentService = useInjection(ConfigsDocumentService);
  const revealed: Nullable<TConfigsReveal> = documentService.revealed;

  useEffect(() => {
    if (revealed) {
      documentService.clearRevealed();
    }
  }, [documentService, revealed]);

  return revealed;
}
