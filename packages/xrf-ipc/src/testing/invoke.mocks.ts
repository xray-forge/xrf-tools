import { jest } from "@jest/globals";
import { Optional } from "@xrf/types";

// Types only: a command module would load Tauri's real `invoke` before a test setup's `jest.mock` replaces it.
import type { IIpcCommandSignatures } from "#/commands/signatures";
import type { ETransportCommand } from "#/commands/transport";
import { MOCK_TRANSPORT_ENDPOINT } from "#/testing/bulk.mocks";

/**
 * Function that answers a command of `K` from its arguments.
 */
export type IpcCommandAnswer<K extends keyof IIpcCommandSignatures> = (
  args: IIpcCommandSignatures[K]["args"]
) => IIpcCommandSignatures[K]["result"] | Promise<IIpcCommandSignatures[K]["result"]>;

/**
 * Mocked answer of one command: its result, or a function of the command's arguments.
 *
 * A function that throws or rejects fails the command with that error, as the backend does.
 */
export type IpcCommandMock<K extends keyof IIpcCommandSignatures> =
  IIpcCommandSignatures[K]["result"] | IpcCommandAnswer<K>;

/**
 * Mocked answers keyed by command member, each typed by its command.
 *
 * A command not listed resolves to null, except `transport|get_endpoint`, which returns the mocked endpoint.
 */
export type IpcCommandMocks = { [K in keyof IIpcCommandSignatures]?: IpcCommandMock<K> };

/**
 * Mock of Tauri's `isTauri`, true by default.
 */
export const mockIsTauri = jest.fn((): boolean => true);

const state: { handlers: Partial<Record<string, unknown>> } = { handlers: {} };

/**
 * Transport's endpoint command, written out since its enum cannot be loaded here; the type checks the text.
 */
const GET_ENDPOINT: `${ETransportCommand.GET_ENDPOINT}` = "plugin:transport|get_endpoint";

/**
 * Answers of the commands that do not default to null.
 */
const DEFAULT_RESPONSES: Partial<Record<string, unknown>> = { [GET_ENDPOINT]: MOCK_TRANSPORT_ENDPOINT };

/**
 * Sets the mocked commands' answers, replacing the earlier ones.
 *
 * @param mocks - Answers keyed by command member, such as `EVisualsCommand.OPEN_MODEL`.
 */
export function mockIpcCommands(mocks: IpcCommandMocks): void {
  state.handlers = mocks;
}

/**
 * Clears the mocked commands' answers, but not the recorded calls.
 */
export function resetMockInvoke(): void {
  state.handlers = {};
}

/**
 * Restores the mocked runtime to the desktop default.
 */
export function resetMockIsTauri(): void {
  mockIsTauri.mockReset();
  mockIsTauri.mockReturnValue(true);
}

/**
 * Mock of Tauri's `invoke` that answers from `mockIpcCommands` and records the channels it is passed.
 *
 * @param command - Command name to invoke.
 * @param args - Arguments passed to a configured function.
 * @returns The configured answer, or the command's default.
 */
export const mockInvoke = jest.fn(async (command: string, args?: Record<string, unknown>): Promise<unknown> => {
  const handler: unknown = state.handlers[command] ?? DEFAULT_RESPONSES[command];

  for (const value of Object.values(args ?? {})) {
    if (value instanceof MockChannel) {
      channelState.handed.set(value, command);
    }
  }

  if (typeof handler === "function") {
    return (handler as (args?: Record<string, unknown>) => unknown)(args);
  }

  return handler ?? null;
});

/**
 * Lists the arguments of every call of a command since `mockInvoke` was last cleared, in call order.
 *
 * @param command - Command member, such as `ERenderCommand.SET_CAMERA`.
 */
export function listMockInvokeCalls<K extends keyof IIpcCommandSignatures>(
  command: K
): Array<IIpcCommandSignatures[K]["args"]> {
  return mockInvoke.mock.calls
    .filter(([name]) => name === command)
    .map(([, args]) => args as IIpcCommandSignatures[K]["args"]);
}

/**
 * Channels constructed since the last reset, in creation order, and the command each was passed to.
 *
 * A test delivers progress by calling the `onmessage` of a command's channel, as the backend does.
 */
const channelState: { created: Array<MockChannel<unknown>>; handed: Map<MockChannel<unknown>, string> } = {
  created: [],
  handed: new Map(),
};

/**
 * Mock of Tauri's `Channel` with the two members production code uses: `id` and `onmessage`.
 */
export class MockChannel<T> {
  public static nextId: number = 0;

  public id: number;
  public onmessage: (message: T) => void = () => {};

  public constructor(onmessage?: (message: T) => void) {
    this.id = ++MockChannel.nextId;

    if (onmessage) {
      this.onmessage = onmessage;
    }

    channelState.created.push(this as MockChannel<unknown>);
  }
}

/**
 * Returns the channels constructed since the last reset, in creation order.
 */
export function getMockChannels(): Array<MockChannel<unknown>> {
  return channelState.created;
}

/**
 * Returns the channels passed to a command since the last reset, in creation order.
 *
 * Clearing `mockInvoke` does not clear them.
 *
 * @param command - Command member, such as `ERenderCommand.ATTACH_VIEWPORT`.
 */
export function getMockChannelsHandedTo(command: keyof IIpcCommandSignatures): Array<MockChannel<unknown>> {
  return channelState.created.filter((channel: MockChannel<unknown>) => channelState.handed.get(channel) === command);
}

/**
 * Delivers a message through the most recently constructed channel.
 *
 * @param message - Payload to deliver.
 */
export function emitMockChannelMessage(message: unknown): void {
  const channel: Optional<MockChannel<unknown>> = channelState.created.at(-1);

  if (!channel) {
    throw new Error("No channel has been constructed to deliver a message through.");
  }

  channel.onmessage(message);
}

/**
 * Clears the recorded channels.
 */
export function resetMockChannels(): void {
  channelState.created = [];
  channelState.handed.clear();
}
