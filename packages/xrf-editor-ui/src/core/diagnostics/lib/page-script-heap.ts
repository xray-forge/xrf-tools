import { Nullable } from "@xrf/types";

/**
 * Size of the page's JavaScript heap in bytes, as a Chromium-based webview reports it.
 */
export interface IPageScriptHeap {
  used: number;
  total: number;
  /** Size the engine never grows the heap past. */
  limit: number;
}

/**
 * Non-standard `performance.memory` of Chromium, which no lib declaration covers.
 */
interface IChromiumPerformance extends Performance {
  memory?: {
    usedJSHeapSize: number;
    totalJSHeapSize: number;
    jsHeapSizeLimit: number;
  };
}

/**
 * Reads the size of the page's script heap.
 *
 * @returns Heap size, or null where `performance.memory` is missing, as in WebKit and jsdom.
 */
export function readPageScriptHeap(): Nullable<IPageScriptHeap> {
  const memory: IChromiumPerformance["memory"] = (performance as IChromiumPerformance).memory;

  return memory ? { used: memory.usedJSHeapSize, total: memory.totalJSHeapSize, limit: memory.jsHeapSizeLimit } : null;
}
