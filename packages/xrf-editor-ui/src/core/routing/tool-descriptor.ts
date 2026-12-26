import { Optional } from "@xrf/types";
import { lazy } from "react";

import { IToolDescriptor, IToolMetadata, IToolRuntime } from "@/core/routing/tool";

/**
 * Runtime of a tool, given directly or as a deferred loader.
 */
export type TToolDescriptorOptions =
  (IToolRuntime & { load?: never }) | { load: () => Promise<IToolRuntime>; Component?: never; container?: never };

/**
 * Creates a tool descriptor from its metadata and its runtime.
 *
 * A given component is used directly; a loader makes it lazy, and preloading and rendering share one load. A failed
 * preload is silent, but opening the tool still reports the error.
 *
 * @param metadata - Tool identity and presentation.
 * @param options - Component with optional bindings, or a deferred runtime loader.
 */
export function createToolDescriptor(metadata: IToolMetadata, options: TToolDescriptorOptions): IToolDescriptor {
  if (!options.load) {
    return { ...metadata, ...options };
  }

  const loadRuntime = options.load;

  let pending: Optional<Promise<IToolRuntime>>;

  function load(): Promise<IToolRuntime> {
    return (pending ??= loadRuntime());
  }

  /**
   * Loads the runtime ahead of use; resolves even when loading fails.
   */
  async function preload(): Promise<void> {
    try {
      await load();
    } catch {
      // The rejected promise is kept, so opening the tool reaches its error boundary.
    }
  }

  return {
    ...metadata,
    Component: lazy(() => load().then((runtime) => ({ default: runtime.Component }))),
    load,
    preload,
  };
}
