import type { Args } from "@storybook/react-vite";
import { Optional } from "@xrf/types";
import { useCallback } from "react";
import { useArgs } from "storybook/preview-api";

/**
 * Creates a controlled component's change handler that writes the change into the story's args.
 *
 * The component and the Controls panel then show the change, and the story's own action logs it. Call the hook only
 * from a story function: in a component with React state, a re-render leaves Storybook's hook context and `useArgs`
 * throws.
 *
 * @param action - Handler from the story's args, usually `fn()`; undefined when a story removes it.
 * @param toArgs - Returns the args to update from the new values, with the current args last.
 * @returns The change handler.
 */
export function useArgChange<TArgs extends Args, TValues extends Array<unknown>>(
  action: Optional<(...values: TValues) => void>,
  toArgs: (...params: [...TValues, NoInfer<TArgs>]) => Partial<TArgs>
): (...values: TValues) => void {
  const [args, updateArgs] = useArgs<TArgs>();

  return useCallback(
    (...values: TValues) => {
      updateArgs(toArgs(...values, args));
      action?.(...values);
    },
    [action, args, toArgs, updateArgs]
  );
}
