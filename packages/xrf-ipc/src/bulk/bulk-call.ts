/**
 * Call of a bulk route as plain data, which the generated `<plugin>-bulk.ts` wrappers return.
 *
 * The page fetches it with `fetchBulk` or passes it to another thread to fetch.
 */
export interface IBulkCall {
  /** Route as `<plugin>/<route>`, such as `levels/read_sector`. */
  route: string;
  /** Route arguments, sent as the JSON body. */
  args: Record<string, unknown>;
}
