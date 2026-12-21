import { describe, expect, it, jest } from "@jest/globals";
import { act, renderHook, RenderHookResult } from "@testing-library/react";
import { Nullable } from "@xrf/types";

import {
  ITranslationValidation,
  IUseTranslationValidationOptions,
  TValidateText,
  useTranslationValidation,
} from "./use-translation-validation";

interface IPendingAnswer {
  text: string;
  answer: (error: Nullable<string>) => Promise<void>;
}

type TValidationProps = Omit<IUseTranslationValidationOptions, "validateText">;

function renderValidation(initial: TValidationProps): {
  hook: RenderHookResult<ITranslationValidation, TValidationProps>;
  asked: Array<IPendingAnswer>;
} {
  const asked: Array<IPendingAnswer> = [];
  const validateText: TValidateText = jest.fn(
    (_language: string, text: string) =>
      new Promise<Nullable<string>>((resolve) => {
        asked.push({
          text,
          answer: async (error: Nullable<string>) => {
            await act(async () => resolve(error));
          },
        });
      })
  );
  const hook = renderHook((props: TValidationProps) => useTranslationValidation({ ...props, validateText }), {
    initialProps: initial,
  });

  return { hook, asked };
}

describe("useTranslationValidation", () => {
  it("reports what the backend found wrong with a committed text, and nothing for a writable one", async () => {
    const { hook, asked } = renderValidation({ language: "eng" });

    act(() => hook.result.current.validate("хлеб"));
    act(() => hook.result.current.validate("bread"));
    await asked[1].answer(null);
    await asked[0].answer("х");

    expect(hook.result.current.getErrorOf("хлеб")).toBe("х");
    expect(hook.result.current.getErrorOf("bread")).toBeNull();
    expect(hook.result.current.getErrorOf(null)).toBeNull();
  });

  // A cell an undo puts back shows the error its text had, without asking again.
  it("keeps a text's error for as long as the language stays", async () => {
    const { hook, asked } = renderValidation({ language: "eng" });

    act(() => hook.result.current.validate("хлеб"));
    await asked[0].answer("х");

    hook.rerender({ language: "rus" });
    expect(hook.result.current.getErrorOf("хлеб")).toBeNull();

    hook.rerender({ language: "eng" });
    expect(hook.result.current.getErrorOf("хлеб")).toBe("х");
    expect(asked).toHaveLength(1);
  });
});
