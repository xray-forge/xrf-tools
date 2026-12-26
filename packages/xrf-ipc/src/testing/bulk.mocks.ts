import { jest } from "@jest/globals";

// Types only, as in `invoke.mocks`: no command module may load before a test setup mocks Tauri.
import type { IIpcBulkRouteSignatures } from "#/commands/signatures";
import type { TransportEndpoint } from "#/types/xrf-editor-core";

/**
 * Bytes a route returns, as a buffer or a view.
 */
export type IpcBulkBytes = ArrayBuffer | ArrayBufferView;

/**
 * Function that answers a route of `K` from its arguments.
 */
export type IpcBulkRouteRead<K extends keyof IIpcBulkRouteSignatures> = (
  args: IIpcBulkRouteSignatures[K]["args"]
) => IpcBulkBytes | Promise<IpcBulkBytes>;

/**
 * Asynchronous form of `IpcBulkRouteRead`, which a `jest.fn` can implement.
 */
export type IpcBulkRouteFetch<K extends keyof IIpcBulkRouteSignatures> = (
  args: IIpcBulkRouteSignatures[K]["args"]
) => Promise<ArrayBuffer>;

/**
 * Mocked answer of one bulk route: bytes, or a function of the route's arguments.
 *
 * A function that throws or rejects fails the route with that message, as the backend does.
 */
export type IpcBulkRouteMock<K extends keyof IIpcBulkRouteSignatures> = IpcBulkBytes | IpcBulkRouteRead<K>;

/**
 * Mocked answers keyed by bulk route member, each typed by its route.
 */
export type IpcBulkRouteMocks = { [K in keyof IIpcBulkRouteSignatures]?: IpcBulkRouteMock<K> };

/**
 * Endpoint of the mocked transport, which `transport|get_endpoint` returns by default.
 */
export const MOCK_TRANSPORT_ENDPOINT: TransportEndpoint = { origin: "http://127.0.0.1:1", token: "token" };

const state: { handlers: Partial<Record<string, unknown>> } = { handlers: {} };

/**
 * Sets the mocked transport's answers, replacing the earlier ones.
 *
 * @param mocks - Answers keyed by route member, such as `ELevelsBulkRoute.READ_SCREENSHOT`.
 */
export function mockIpcBulkRoutes(mocks: IpcBulkRouteMocks): void {
  state.handlers = mocks;
}

/**
 * Clears the mocked transport's answers and recorded calls.
 */
export function resetMockBulk(): void {
  state.handlers = {};
  mockFetch.mockClear();
}

/**
 * Returns the route a bulk request's URL names.
 */
function toMockBulkRoute(url: string): string {
  return url.startsWith(MOCK_TRANSPORT_ENDPOINT.origin) ? url.slice(MOCK_TRANSPORT_ENDPOINT.origin.length + 1) : url;
}

/**
 * Lists the arguments of every fetch of a route since the last reset, in call order.
 *
 * @param route - Bulk route member, such as `EAssetsBulkRoute.READ_ASSET`.
 */
export function listMockBulkCalls<K extends keyof IIpcBulkRouteSignatures>(
  route: K
): Array<IIpcBulkRouteSignatures[K]["args"]> {
  return mockFetch.mock.calls
    .filter(([input]) => toMockBulkRoute(String(input)) === route)
    .map(([, init]) => JSON.parse(String(init?.body ?? "{}")) as IIpcBulkRouteSignatures[K]["args"]);
}

/**
 * Returns a route's answer as a buffer, copying only the region a view covers.
 */
function toBuffer(bytes: unknown): ArrayBuffer {
  if (bytes instanceof ArrayBuffer) {
    return bytes;
  }

  if (ArrayBuffer.isView(bytes)) {
    return bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer;
  }

  throw new Error(`A mocked bulk route answered ${typeof bytes}, not bytes`);
}

/**
 * Creates a response with the members the transport's callers read.
 */
function toResponse(status: number, body: ArrayBuffer | string): Response {
  const isText: boolean = typeof body === "string";

  return {
    arrayBuffer: async () => (isText ? new TextEncoder().encode(body as string).buffer : body),
    headers: new Map([["content-type", isText ? "application/json" : "application/octet-stream"]]),
    ok: status >= 200 && status < 300,
    status,
    statusText: "",
    text: async () => (isText ? (body as string) : ""),
  } as unknown as Response;
}

/**
 * Mock of the page's `fetch` that answers bulk routes from `mockIpcBulkRoutes`; a route not configured gets a 404.
 */
export const mockFetch = jest.fn(async (input: string | URL | Request, init?: RequestInit): Promise<Response> => {
  const route: string = toMockBulkRoute(String(input));
  const handler: unknown = state.handlers[route];

  if (handler === undefined) {
    return toResponse(404, JSON.stringify(`No mocked answer for transport route '${route}'`));
  }

  try {
    const args: Record<string, unknown> = init?.body ? JSON.parse(String(init.body)) : {};
    const answer: unknown =
      typeof handler === "function" ? await (handler as (args: Record<string, unknown>) => unknown)(args) : handler;

    return toResponse(200, toBuffer(answer));
  } catch (error: unknown) {
    return toResponse(500, JSON.stringify(error instanceof Error ? error.message : String(error)));
  }
});
