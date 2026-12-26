import { jest } from "@jest/globals";

/**
 * Stub of a flow, which returns the flow's promise.
 */
type TFlowStub = (...args: Array<any>) => Promise<unknown>;

/**
 * Replaces a `@LatestFlow` or `@LeadingFlow` method of one instance with a stub.
 *
 * `jest.spyOn` cannot do this: the decorator defines the method as a read-only property of the instance, and its type
 * is the generator rather than the promise callers receive.
 *
 * @param instance - Instance whose flow is replaced.
 * @param key - Name of the flow method.
 * @param answer - Implementation of the stub; resolves with undefined by default.
 */
export function mockFlow<T extends object>(
  instance: T,
  key: keyof T,
  answer: TFlowStub = async () => undefined
): jest.Mock<TFlowStub> {
  const stub: jest.Mock<TFlowStub> = jest.fn(answer);

  Object.defineProperty(instance, key, { configurable: true, value: stub });

  return stub;
}
