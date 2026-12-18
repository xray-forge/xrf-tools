import { describe, expect, it, jest } from "@jest/globals";
import { EventBus } from "@wirestate/core";

import { SESSION_CHANGE_EVENT, SessionPartResource } from "#/session/index";
import { ESessionRootChange, SessionChange } from "#/types/xrf-editor-core";
import { SessionSnapshot } from "#/types/xrf-session";

import { mockContainer } from "../../test/container";

const PART: string = "levelMap";

function snapshot(value: string, revision: number, sessionId: string = "level"): SessionSnapshot<string> {
  return { sessionId, revision, value };
}

function kept(revision: number, staleParts: Array<string>, sessionId: string = "level"): SessionChange {
  return { revision, root: { kind: ESessionRootChange.KEPT }, sessionId, staleParts, isViewRenewed: false };
}

async function flush(): Promise<void> {
  for (let index: number = 0; index < 5; index += 1) {
    await Promise.resolve();
  }
}

describe("SessionPartResource", () => {
  it("reads its part as it attaches, and once again for a change naming it", async () => {
    const bus: EventBus = mockContainer().get(EventBus);
    const query = jest
      .fn<(sessionId: string) => Promise<SessionSnapshot<string>>>()
      .mockResolvedValueOnce(snapshot("first", 0))
      .mockResolvedValueOnce(snapshot("second", 1));
    const resource: SessionPartResource<string> = new SessionPartResource(bus, [PART], query);

    await resource.attach("level");

    expect(resource.value).toBe("first");

    bus.emit<SessionChange>(SESSION_CHANGE_EVENT, kept(1, [PART]));
    await flush();

    expect(query).toHaveBeenCalledTimes(2);
    expect(resource.value).toBe("second");
    expect(resource.snapshot?.revision).toBe(1);
  });

  it("reads nothing again for another part, another opening, or a change it holds already", async () => {
    const bus: EventBus = mockContainer().get(EventBus);
    const query = jest
      .fn<(sessionId: string) => Promise<SessionSnapshot<string>>>()
      .mockResolvedValue(snapshot("held", 2));
    const resource: SessionPartResource<string> = new SessionPartResource(bus, [PART], query);

    await resource.attach("level");

    bus.emit<SessionChange>(SESSION_CHANGE_EVENT, kept(3, ["spawn"]));
    bus.emit<SessionChange>(SESSION_CHANGE_EVENT, kept(3, [PART], "another"));
    bus.emit<SessionChange>(SESSION_CHANGE_EVENT, kept(2, [PART]));
    await flush();

    expect(query).toHaveBeenCalledTimes(1);
  });

  it("reads again for an opening derived anew, which lets every part go", async () => {
    const bus: EventBus = mockContainer().get(EventBus);
    const query = jest
      .fn<(sessionId: string) => Promise<SessionSnapshot<string>>>()
      .mockResolvedValueOnce(snapshot("first", 0))
      .mockResolvedValueOnce(snapshot("derived", 1));
    const resource: SessionPartResource<string> = new SessionPartResource(bus, [PART], query);

    await resource.attach("level");

    bus.emit<SessionChange>(SESSION_CHANGE_EVENT, {
      revision: 1,
      root: { kind: ESessionRootChange.DERIVED },
      sessionId: "level",
      staleParts: [],
      isViewRenewed: true,
    });
    await flush();

    expect(resource.value).toBe("derived");
  });

  it("drops an answer older than the one held, and one for an opening let go", async () => {
    const bus: EventBus = mockContainer().get(EventBus);
    const answers: Array<(answer: SessionSnapshot<string>) => void> = [];
    const query = jest.fn<(sessionId: string) => Promise<SessionSnapshot<string>>>(
      () => new Promise((resolve) => answers.push(resolve))
    );
    const resource: SessionPartResource<string> = new SessionPartResource(bus, [PART], query);

    const attached: Promise<void> = resource.attach("level");

    answers[0](snapshot("newer", 3));
    await attached;

    bus.emit<SessionChange>(SESSION_CHANGE_EVENT, kept(4, [PART]));
    answers[1](snapshot("older", 2));
    await flush();

    expect(resource.value).toBe("newer");

    bus.emit<SessionChange>(SESSION_CHANGE_EVENT, kept(5, [PART]));
    resource.detach();
    answers[2](snapshot("late", 5));
    await flush();

    expect(resource.value).toBeNull();
  });

  it("keeps what it holds while the opening's own files move, and where a read fails", async () => {
    const bus: EventBus = mockContainer().get(EventBus);
    const query = jest
      .fn<(sessionId: string) => Promise<SessionSnapshot<string>>>()
      .mockResolvedValueOnce(snapshot("shown", 0))
      .mockRejectedValueOnce(new Error("cannot read"));
    const resource: SessionPartResource<string> = new SessionPartResource(bus, [PART], query);

    await resource.attach("level");

    bus.emit<SessionChange>(SESSION_CHANGE_EVENT, {
      revision: 0,
      root: { kind: ESessionRootChange.DERIVING },
      sessionId: "level",
      staleParts: [],
      isViewRenewed: false,
    });

    expect(resource.value).toBe("shown");
    expect(query).toHaveBeenCalledTimes(1);

    bus.emit<SessionChange>(SESSION_CHANGE_EVENT, kept(1, [PART]));
    await flush();

    expect(resource.value).toBe("shown");
    expect(resource.error?.message).toBe("cannot read");
  });

  // An open's first read overtaken by its catch-up: whoever waits on the attach finds the part read, not dropped.
  it("settles an attach once the read overtaking its own lands", async () => {
    const bus: EventBus = mockContainer().get(EventBus);
    const answers: Array<(answer: SessionSnapshot<string>) => void> = [];
    const query = jest.fn<(sessionId: string) => Promise<SessionSnapshot<string>>>(
      () => new Promise((resolve) => answers.push(resolve))
    );
    const resource: SessionPartResource<string> = new SessionPartResource(bus, [PART], query);
    let isSettled: boolean = false;

    const attached: Promise<void> = resource.attach("level").then(() => {
      isSettled = true;
    });

    bus.emit<SessionChange>(SESSION_CHANGE_EVENT, {
      revision: 1,
      root: { kind: ESessionRootChange.DERIVED },
      sessionId: "level",
      staleParts: [],
      isViewRenewed: true,
    });
    answers[0](snapshot("overtaken", 0));
    await flush();

    expect(isSettled).toBe(false);

    answers[1](snapshot("derived", 1));
    await attached;

    expect(resource.value).toBe("derived");
  });

  it("hears no change once let go", async () => {
    const bus: EventBus = mockContainer().get(EventBus);
    const query = jest
      .fn<(sessionId: string) => Promise<SessionSnapshot<string>>>()
      .mockResolvedValue(snapshot("held", 0));
    const resource: SessionPartResource<string> = new SessionPartResource(bus, [PART], query);

    await resource.attach("level");
    resource.detach();

    bus.emit<SessionChange>(SESSION_CHANGE_EVENT, kept(1, [PART]));
    await flush();

    expect(query).toHaveBeenCalledTimes(1);
    expect(resource.value).toBeNull();
  });

  it("reads a keyed part by the key it is attached with, and again by that key for a change naming it", async () => {
    const bus: EventBus = mockContainer().get(EventBus);
    const query = jest
      .fn<(sessionId: string, key: number) => Promise<SessionSnapshot<string>>>()
      .mockImplementation((sessionId: string, key: number) => Promise.resolve(snapshot(`object ${key}`, 0, sessionId)));
    const resource: SessionPartResource<string, number> = new SessionPartResource(bus, [PART], query);

    await resource.attach("level", 3);

    expect(resource.value).toBe("object 3");

    query.mockResolvedValueOnce(snapshot("object 3 moved", 1));
    bus.emit<SessionChange>(SESSION_CHANGE_EVENT, kept(1, [PART]));
    await flush();

    expect(query.mock.calls).toEqual([
      ["level", 3],
      ["level", 3],
    ]);
    expect(resource.value).toBe("object 3 moved");
  });

  // One object's description never stands for another's while the other's is read.
  it("lets one key's answer go as it is attached with another, and drops that key's answer landing late", async () => {
    const bus: EventBus = mockContainer().get(EventBus);
    const answers: Array<(answer: SessionSnapshot<string>) => void> = [];
    const query = jest.fn<(sessionId: string, key: number) => Promise<SessionSnapshot<string>>>(
      () => new Promise((resolve) => answers.push(resolve))
    );
    const resource: SessionPartResource<string, number> = new SessionPartResource(bus, [PART], query);

    const first: Promise<void> = resource.attach("level", 1);

    answers[0](snapshot("object 1", 0));
    await first;

    bus.emit<SessionChange>(SESSION_CHANGE_EVENT, kept(1, [PART]));
    void resource.attach("level", 2);

    expect(resource.value).toBeNull();
    expect(resource.isLoading).toBe(true);

    answers[1](snapshot("object 1 late", 1));
    await flush();

    expect(resource.value).toBeNull();

    answers[2](snapshot("object 2", 1));
    await flush();

    expect(resource.value).toBe("object 2");
  });

  it("keeps what it holds as it is attached again with the same key, reading it again", async () => {
    const bus: EventBus = mockContainer().get(EventBus);
    const answers: Array<(answer: SessionSnapshot<string>) => void> = [];
    const query = jest.fn<(sessionId: string, key: { index: number }) => Promise<SessionSnapshot<string>>>(
      () => new Promise((resolve) => answers.push(resolve))
    );
    const resource: SessionPartResource<string, { index: number }> = new SessionPartResource(bus, [PART], query);

    const first: Promise<void> = resource.attach("level", { index: 1 });

    answers[0](snapshot("object 1", 0));
    await first;
    void resource.attach("level", { index: 1 });

    expect(resource.value).toBe("object 1");
    expect(query).toHaveBeenCalledTimes(2);
  });
});
