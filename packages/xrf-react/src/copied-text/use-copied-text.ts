import { useCallback, useEffect, useState } from "react";

/**
 * Milliseconds a copy is reported as done, counted from the latest copy.
 */
export const COPIED_FOR: number = 1500;

/**
 * Clipboard copy with its recent success.
 */
export interface ICopiedText {
  /** Whether a copy succeeded within the last {@link COPIED_FOR} milliseconds. */
  isCopied: boolean;
  /** Copies text, given now or as a promise; without a clipboard it does nothing. */
  copy: (text: string | Promise<string>) => void;
}

/**
 * Copies text to the clipboard and reports a recent success.
 *
 * @param onFailure - Called with the reason when the clipboard refuses a copy or the text's promise rejects.
 * @returns The copy callback, and whether it just succeeded.
 */
export function useCopiedText(onFailure: (error: unknown) => void): ICopiedText {
  // Number of successful copies in the current window, so each one restarts it; zero means no window.
  const [copies, setCopies] = useState<number>(0);

  const copy = useCallback(
    (text: string | Promise<string>) => {
      const { clipboard } = navigator;

      // The clipboard receives the promise itself, because a browser allows a write only while it handles the click.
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
