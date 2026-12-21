import { Logger } from "@xrf/logging";
import { useLogger } from "@xrf/logging/react";
import { Nullable } from "@xrf/types";
import { useCallback, useRef, useState } from "react";

/** One text in one language as a single key. `\0` occurs in no language tag. */
function toTextKey(language: string, text: string): string {
  return `${language}\0${text}`;
}

/** Reports the first character a language cannot hold, or `null` when the value is writable. */
export type TValidateText = (language: string, text: string) => Promise<Nullable<string>>;

export interface IUseTranslationValidationOptions {
  /** Language being translated into, whose code page decides what a text may hold. */
  language: string;
  /** Performs the validation, usually the service call that reaches the backend. */
  validateText: TValidateText;
}

export interface ITranslationValidation {
  /** What is wrong with a text in the language translated into, as last validated, or `null`. */
  getErrorOf: (text: Nullable<string>) => Nullable<string>;
  /** Validates a text just committed to a cell. */
  validate: (text: string) => void;
}

/**
 * Validation errors by text rather than by cell: whether a language can hold a text depends on nothing else, so a cell
 * an undo or a redo puts back shows the error its text had.
 *
 * @param options - The language translated into and how to validate a text.
 * @param options.language - Language being translated into.
 * @param options.validateText - Performs the validation.
 * @returns Reading a text's error, and validating a committed text.
 */
export function useTranslationValidation({
  language,
  validateText,
}: IUseTranslationValidationOptions): ITranslationValidation {
  const log: Logger = useLogger(__MODULE_NAME__);

  const [errors, setErrors] = useState<Record<string, string>>({});

  // Held rather than closed over, because callers pass a fresh arrow every render and validating must not
  // re-identify the commit handler with it.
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
            // Most answers say nothing is wrong, and re-identifying the map for one of those would redraw
            // the whole table on every commit.
            if ((current[key] ?? null) === error) {
              return current;
            }

            const { [key]: _cleared, ...rest } = current;

            return error ? { ...rest, [key]: error } : rest;
          });
        })
        // Only an unexpected throw reaches this: the service answers `null` for a backend that refused, so a text
        // whose validation broke is left reading as writable and the reason has nowhere else to go.
        .catch((reason: unknown) => log.warn("Could not validate a translation value:", language, reason));
    },
    [language, log]
  );

  return { getErrorOf, validate };
}
