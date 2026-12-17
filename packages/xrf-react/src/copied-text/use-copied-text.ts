import { useCallback, useEffect, useState } from "react";

/** Milliseconds a copy is said to be done, counted from the latest copy. */
export const COPIED_FOR: number = 1500;

/** Text copied to the clipboard, and whether it was a moment ago. */
export interface ICopiedText {
  /** Whether the last copy succeeded within the last moment, for a control to say so. */
  isCopied: boolean;
  /** Copies the text, at once or as it comes, failing to the given handler where there is none or it is refused. */
  copy: (text: string | Promise<string>) => void;
}

/**
 * @param onFailure - Told why the clipboard refused a copy.
 * @returns What copies text, and whether it just did.
 */
export function useCopiedText(onFailure: (error: unknown) => void): ICopiedText {
  // Counts successful copies within the current window, so each one restarts it; zero is no window.
  const [copies, setCopies] = useState<number>(0);

  const copy = useCallback(
    (text: string | Promise<string>) => {
      const { clipboard } = navigator;

      // Handed over as a promise: a browser lets a page write only as the click is answered, not once the text has come.
      (typeof text === "string"
        ? clipboard?.writeText(text)
        : clipboard?.write([
            new ClipboardItem({ "text/plain": text.then((it: string) => new Blob([it], { type: "text/plain" })) }),
          ])
      )
        ?.then(() => setCopies((count) => count + 1))
        .catch(onFailure);
    },
    [onFailure]
  );

  useEffect(() => {
    if (copies === 0) {
      return;
    }

    const timeout: ReturnType<typeof setTimeout> = setTimeout(() => setCopies(0), COPIED_FOR);

    return () => clearTimeout(timeout);
  }, [copies]);

  return { copy, isCopied: copies > 0 };
}
