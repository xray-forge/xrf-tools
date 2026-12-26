import { Logger } from "@xrf/logging";
import { useLogger } from "@xrf/logging/react";
import { Nullable } from "@xrf/types";
import { useCallback, useRef, useState } from "react";

/**
 * Joins a language and a text into one key; `\0` occurs in no language tag.
 */
function toTextKey(language: string, text: string): string {
  return `${language}\0${text}`;
}

/**
 * Validates a text and answers with an error for the first character the language cannot hold, or null when it is
 * writable.
 */
export type TValidateText = (language: string, text: string) => Promise<Nullable<string>>;

export interface IUseTranslationValidationOptions {
  /** Target language, whose code page decides what a text can hold. */
  language: string;
  /** Performs the validation, usually through the backend. */
  validateText: TValidateText;
}

export interface ITranslationValidation {
  /** Returns the last validation error of a text in the target language, or null when it has none. */
  getErrorOf: (text: Nullable<string>) => Nullable<string>;
  /** Validates a text committed to a cell. */
  validate: (text: string) => void;
}

/**
 * Validates committed texts and keeps their errors by text, not by cell.
 *
 * Only the language decides whether a text is writable, so a cell restored by undo or redo shows its old error at once.
 *
 * @param options - Language to validate in, and the validation to run.
 * @param options.language - Target language.
 * @param options.validateText - Validation to run.
 * @returns Functions that read the error of a text and validate a committed one.
 */
export function useTranslationValidation({
  language,
  validateText,
}: IUseTranslationValidationOptions): ITranslationValidation {
  const log: Logger = useLogger(__MODULE_NAME__);

  const [errors, setErrors] = useState<Record<string, string>>({});

  // Kept in a ref, because callers pass a new function on every render and `validate` must keep its identity.
  const validateTextRef = useRef<TValidateText>(validateText);

  validateTextRef.current = validateText;

  const getErrorOf = useCallback(
    (text: Nullable<string>): Nullable<string> => (text === null ? null : (errors[toTextKey(language, text)] ?? null)),
    [errors, language]
  );

  const validate = useCallback(
    (text: string): void => {
      const key: string = toTextKey(language, text);

      validateTextRef
        .current(language, text)
        .then((error: Nullable<string>) => {
          if (error) {
            log.info("Translation value cannot be written:", language, error);
          }

          setErrors((current: Record<string, string>) => {
            // Most answers change nothing, and a new map for each would redraw the whole table on every commit.
            if ((current[key] ?? null) === error) {
              return current;
            }

            const { [key]: _cleared, ...rest } = current;

            return error ? { ...rest, [key]: error } : rest;
          });
        })
        // Only an unexpected error gets here, since the service answers null when the backend fails. The text then
        // reads as writable, and only the log has the reason.
        .catch((reason: unknown) => log.warn("Could not validate a translation value:", language, reason));
    },
    [language, log]
  );

  return { getErrorOf, validate };
}
