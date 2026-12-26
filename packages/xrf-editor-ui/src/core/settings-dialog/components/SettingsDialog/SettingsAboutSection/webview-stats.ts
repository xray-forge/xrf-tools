import { Nullable } from "@xrf/types";

import { IPageScriptHeap, readPageScriptHeap } from "@/core/diagnostics/lib";

/**
 * Figures the window reads about itself without the backend.
 */
export interface IWebviewStats {
  /** Script heap, or `null` when the engine does not report it. */
  heap: Nullable<IPageScriptHeap>;
  /** Elements in the document; a leaking view makes it grow. */
  nodes: number;
  /** Load time of the document in milliseconds, or `null` while it loads. */
  loadDuration: Nullable<number>;
  /** Milliseconds since the document began loading. */
  age: number;
}

/**
 * Reads the webview's figures.
 *
 * Only WebView2 reports a heap; WebKit on other platforms and jsdom in tests do not.
 *
 * @returns The current figures.
 */
export function readWebviewStats(): IWebviewStats {
  const navigation: Nullable<PerformanceNavigationTiming> = readNavigationTiming();

  return {
    heap: readPageScriptHeap(),
    nodes: document.getElementsByTagName("*").length,
    // Zero until the load event ends, which counts as still loading.
    loadDuration: navigation?.loadEventEnd ? navigation.loadEventEnd - navigation.startTime : null,
    age: performance.now(),
  };
}

/**
 * Returns the navigation entry of this document, or null when the engine keeps none.
 *
 * `getEntriesByType` is called as optional, because jsdom does not implement it.
 */
function readNavigationTiming(): Nullable<PerformanceNavigationTiming> {
  const [entry] = (performance.getEntriesByType?.("navigation") ?? []) as Array<PerformanceNavigationTiming>;

  return entry ?? null;
}
