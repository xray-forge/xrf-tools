import { RenderViewportLayout } from "@xrf/ipc/types/xrf-renderer-contract";
import {
  EWorldCamera,
  EWorldDragEndReason,
  EWorldInputEvent,
  WorldCamera,
  WorldInputButtons,
  WorldInputEvent,
  WorldInputModifiers,
} from "@xrf/ipc/types/xrf-world";
import { assertExhaustive, Nullable } from "@xrf/types";

import { IRenderViewPoint } from "@/core/render/lib/frame/render-view-point";
import { toNativeRect } from "@/core/render/lib/native/contract/native-rect";
import {
  isMainPointerButtonOnly,
  isNoPointerButton,
  isSamePointerButtons,
  isSecondaryPointerButtonOnly,
  NO_POINTER_BUTTONS,
  togglePointerButton,
  toPointerButtons,
} from "@/core/render/lib/native/viewport/native-pointer-buttons";
import { requestNativePointerLock } from "@/core/render/lib/native/viewport/native-pointer-lock";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { ENativeViewportAffordance } from "@/core/render/lib/native/viewport/native-viewport-affordance";
import { NativeViewportHole } from "@/core/render/lib/native/viewport/native-viewport-hole";
import { canFocusViewportOnHover } from "@/core/render/lib/native/viewport/native-viewport-hover-focus";
import { clearWindowTextSelection } from "@/lib/dom/selection";

/**
 * Cursor during a drag, until a lock hides it.
 */
const DRAG_CURSOR: string = "grabbing";

/**
 * Distance a press may travel and still be a click, in CSS pixels.
 *
 * A drag requests its pointer lock only past it, so a right click still opens a menu.
 */
const RENDER_CLICK_SLOP: number = 4;

/**
 * Time within which a second click at the same place belongs to a double click and is ignored, in milliseconds.
 */
const RENDER_DOUBLE_CLICK_TIME: number = 500;

/**
 * Phase of a press over the viewport.
 */
enum EPressPhase {
  /** Neither a click nor a drag yet, still within the slop. */
  PENDING,
  /** Drag reported to the world. */
  DRAGGING,
  /** Cancelled while its button may still be held; ignored until released. */
  CANCELLED,
}

/**
 * Pointer lock state of a press.
 */
enum EPressLock {
  /** Not locked: refused, or not a drag. */
  NONE,
  /** Drag still within the slop, which requests its lock once past it. */
  UNASKED,
  /** Requested and not answered; the drag measures the pointer unlocked meanwhile. */
  REQUESTED,
  LOCKED,
}

/**
 * Press being followed over the viewport.
 */
interface IPress {
  pointerId: number;
  /** Buttons held now, which can change during the press. */
  buttons: WorldInputButtons;
  modifiers: WorldInputModifiers;
  /** Position of the press, in client CSS pixels. */
  originX: number;
  originY: number;
  /** Last position measured without a lock, in client CSS pixels. */
  lastX: number;
  lastY: number;
  phase: EPressPhase;
  lock: EPressLock;
  /** Whether it has travelled past the slop, so its release opens no menu. */
  isTravelled: boolean;
}

/**
 * Last click reported, so the second of a double click is ignored.
 */
interface IClick {
  time: number;
  x: number;
  y: number;
}

/**
 * Click on a viewport.
 */
export interface INativeViewportClick {
  /** Position in CSS pixels from the viewport's top left corner. */
  point: IRenderViewPoint;
  /** Whether Alt was held, which picks through glass. */
  isThrough: boolean;
  /** Whether Ctrl (Cmd on macOS) was held, which adds to or removes from the selection. */
  isToggling: boolean;
}

/**
 * Called for a click on the viewport.
 */
export type TNativeViewportClick = (click: INativeViewportClick) => void;

/**
 * Called with the hover position in CSS pixels from the viewport's top left corner, at most once a frame.
 *
 * The position is null once the pointer leaves or a press starts.
 */
export type TNativeViewportHover = (point: Nullable<IRenderViewPoint>) => void;

/**
 * Optional listeners of a viewport's clicks and hovering.
 */
export interface INativeViewportPointerListeners {
  onClick?: TNativeViewportClick;
  onHover?: TNativeViewportHover;
}

/**
 * Page side of a native viewport: the element the renderer draws under.
 *
 * It opens the hole through the page (`NativeViewportHole`), reports the element's layout and backdrop as they change,
 * and sends pointer and key input to the world.
 *
 * A main-button press released within the slop is a click; past it, a drag. Any other button drags at once, so the
 * camera knows it is held before the pointer moves. A drag locks the pointer past the slop. Drag motion and hovering
 * merge into one event a frame.
 */
export class NativeViewportTarget {
  private readonly hole: NativeViewportHole;
  private readonly hadTabIndex: boolean;
  private frame: number = 0;
  /** Layout last sent, as JSON. */
  private sent: string = "";
  private rect: DOMRect;
  private press: Nullable<IPress> = null;
  /** Whether the press just released travelled past the slop, so its menu event is dropped. */
  private isMenuWithheld: boolean = false;
  private clicked: Nullable<IClick> = null;
  /** Drag motion not yet sent. */
  private moved: { dx: number; dy: number } = { dx: 0, dy: 0 };
  /** Latest hover not yet sent. */
  private hovered: Nullable<IRenderViewPoint> = null;
  /** Cursor of the element before the drag, or null without a drag. */
  private resting: Nullable<string> = null;

  public constructor(
    private readonly element: HTMLElement,
    private readonly viewport: NativeViewport,
    private readonly told: INativeViewportPointerListeners = {}
  ) {
    this.hadTabIndex = element.hasAttribute("tabindex");

    // Focusable, so keys reach it. No outline, so a click shows no ring.
    if (!this.hadTabIndex) {
      element.tabIndex = 0;
    }

    element.style.outline = "none";
    this.hole = new NativeViewportHole(element);
    this.rect = element.getBoundingClientRect();

    for (const [type, listener] of Object.entries(this.listeners)) {
      element.addEventListener(type, listener as EventListener, { passive: false });
    }

    element.ownerDocument.addEventListener("pointerlockchange", this.onPointerLockChange);

    this.poll();
  }

  /**
   * Opens the hole through the page, once the renderer has drawn the window; later calls do nothing.
   */
  public openHole(): void {
    this.hole.open();
  }

  public dispose(): void {
    cancelAnimationFrame(this.frame);

    for (const [type, listener] of Object.entries(this.listeners)) {
      this.element.removeEventListener(type, listener as EventListener);
    }

    this.element.ownerDocument.removeEventListener("pointerlockchange", this.onPointerLockChange);
    this.hole.dispose();

    if (this.press) {
      this.endDrag(this.press, EWorldDragEndReason.CANCELLED);
      this.press = null;
    }

    this.element.style.outline = "";

    if (!this.hadTabIndex) {
      this.element.removeAttribute("tabindex");
    }
  }

  /** Sends the merged motion and a changed layout, once an animation frame. */
  private readonly poll = (): void => {
    this.frame = requestAnimationFrame(this.poll);
    this.rect = this.element.getBoundingClientRect();
    this.flush();

    const scale: number = window.devicePixelRatio;
    const layout: RenderViewportLayout = {
      backdrop: this.hole.getBackdrop(scale),
      rect: toNativeRect(this.rect, scale),
      scale,
    };
    const key: string = JSON.stringify(layout);

    if (key !== this.sent) {
      this.sent = key;
      this.viewport.setLayout(layout);
    }
  };

  private flush(): void {
    if (this.moved.dx !== 0 || this.moved.dy !== 0) {
      this.viewport.sendInput({ dx: this.moved.dx, dy: this.moved.dy, kind: EWorldInputEvent.DRAG_MOVE });
      this.moved = { dx: 0, dy: 0 };
    }

    if (this.hovered) {
      this.viewport.sendInput({ kind: EWorldInputEvent.HOVER, x: this.hovered.x, y: this.hovered.y });
      this.told.onHover?.(this.hovered);
      this.hovered = null;
    }
  }

  private send(event: WorldInputEvent): void {
    // The merged motion goes first, so a drag never ends before its last move.
    this.flush();
    this.viewport.sendInput(event);
  }

  /**
   * Returns a pointer's position in CSS pixels from the element's top left corner.
   */
  private toPoint(pointer: PointerEvent): IRenderViewPoint {
    return { x: pointer.clientX - this.rect.left, y: pointer.clientY - this.rect.top };
  }

  /**
   * Returns the effect of a drag from a point: always the view, until the world reports what lies under the pointer.
   */
  private getAffordance(_point: IRenderViewPoint): ENativeViewportAffordance {
    return ENativeViewportAffordance.VIEW;
  }

  private startDrag(press: IPress, pointer: PointerEvent): void {
    press.phase = EPressPhase.DRAGGING;
    press.lock = EPressLock.UNASKED;
    this.send({ buttons: press.buttons, kind: EWorldInputEvent.DRAG_START, modifiers: press.modifiers });
    // The travel before the drag is its first move, so the view does not jump.
    this.track(press, pointer);

    this.resting ??= this.element.style.cursor;
    this.element.style.cursor = DRAG_CURSOR;

    this.lockPast(press, pointer);
  }

  /**
   * Returns whether a press has travelled past the slop at any time.
   */
  private isPastSlop(press: IPress, pointer: PointerEvent): boolean {
    press.isTravelled ||=
      Math.hypot(pointer.clientX - press.originX, pointer.clientY - press.originY) > RENDER_CLICK_SLOP;

    return press.isTravelled;
  }

  /**
   * Returns whether a press has no lock, held or requested.
   */
  private isUnlocked(press: IPress): boolean {
    return press.lock === EPressLock.NONE || press.lock === EPressLock.UNASKED;
  }

  /**
   * Requests a drag's lock once it is past the slop. This runs on a move, where WebView2 grants a raw lock.
   */
  private lockPast(press: IPress, pointer: PointerEvent): void {
    if (press.lock !== EPressLock.UNASKED || !this.isPastSlop(press, pointer)) {
      return;
    }

    const affordance: ENativeViewportAffordance = this.getAffordance({
      x: press.originX - this.rect.left,
      y: press.originY - this.rect.top,
    });

    switch (affordance) {
      case ENativeViewportAffordance.VIEW:
        // A turn reads the mouse's raw counts, as the game does; a pan keeps the system's motion, which follows the
        // hand.
        return this.lock(press, this.isTurn(press));

      default:
        assertExhaustive(affordance);
    }
  }

  /**
   * Returns whether a drag turns the camera rather than pans it, by the same buttons and modifiers as the camera's
   * controller.
   */
  private isTurn(press: IPress): boolean {
    // todo: Read whether a drag turns from the affordance the world reports for a hover, instead of repeating each
    // controller's button mapping here. The world must answer hovers first.
    const kind: WorldCamera["kind"] = this.viewport.getCameraKind();

    switch (kind) {
      // The main button walks and turns, or orbits with Alt; the secondary alone looks around, and dollies with Alt.
      case EWorldCamera.FLY:
        return (
          isMainPointerButtonOnly(press.buttons) ||
          (isSecondaryPointerButtonOnly(press.buttons) && !press.modifiers.altKey)
        );

      case EWorldCamera.ORBIT:
        return isMainPointerButtonOnly(press.buttons) && !press.modifiers.shiftKey && !press.modifiers.ctrlKey;

      default:
        assertExhaustive(kind);
    }
  }

  /**
   * Handles a button that goes down or up while another is held, which arrives as a move.
   *
   * A pending press becomes a drag, and a drag reports its new buttons.
   */
  private rebutton(press: IPress, pointer: PointerEvent): void {
    const buttons: WorldInputButtons = this.getHeldButtons(press, pointer);

    if (isSamePointerButtons(buttons, press.buttons) || isNoPointerButton(buttons)) {
      return;
    }

    press.buttons = buttons;

    switch (press.phase) {
      case EPressPhase.PENDING:
        return this.startDrag(press, pointer);

      case EPressPhase.DRAGGING:
        return this.send({ buttons, kind: EWorldInputEvent.DRAG_BUTTONS });

      case EPressPhase.CANCELLED:
        return;

      default:
        assertExhaustive(press.phase);
    }
  }

  /**
   * Returns the buttons held after a move.
   *
   * WebView2's raw lock reports none, so the button the move names is toggled instead.
   */
  private getHeldButtons(press: IPress, pointer: PointerEvent): WorldInputButtons {
    if (pointer.buttons !== 0) {
      return toPointerButtons(pointer.buttons);
    }

    return press.lock === EPressLock.LOCKED ? togglePointerButton(press.buttons, pointer.button) : press.buttons;
  }

  /**
   * Adds up a drag's motion: the pointer's movement while locked, or the change of its position otherwise.
   */
  private track(press: IPress, pointer: PointerEvent): void {
    if (press.lock === EPressLock.LOCKED) {
      this.moved.dx += pointer.movementX;
      this.moved.dy += pointer.movementY;

      return;
    }

    this.moved.dx += pointer.clientX - press.lastX;
    this.moved.dy += pointer.clientY - press.lastY;
    press.lastX = pointer.clientX;
    press.lastY = pointer.clientY;
  }

  private lock(press: IPress, isRaw: boolean): void {
    press.lock = EPressLock.REQUESTED;

    void requestNativePointerLock(this.element, isRaw).then((isLocked: boolean) => {
      // The drag ended before its lock arrived: unlock, unless another drag now runs.
      if (this.press !== press || press.phase !== EPressPhase.DRAGGING) {
        if (isLocked && this.press?.phase !== EPressPhase.DRAGGING) {
          this.unlock();
        }

        return;
      }

      // Refused: the drag goes on unlocked with the cursor showing.
      if (!isLocked) {
        press.lock = EPressLock.NONE;
      } else if (this.element.ownerDocument.pointerLockElement === this.element) {
        press.lock = EPressLock.LOCKED;
      }
    });
  }

  private unlock(): void {
    if (this.element.ownerDocument.pointerLockElement === this.element) {
      this.element.ownerDocument.exitPointerLock();
    }
  }

  private endDrag(press: IPress, reason: EWorldDragEndReason): void {
    if (press.phase !== EPressPhase.DRAGGING) {
      return;
    }

    press.lock = EPressLock.NONE;
    this.send({ kind: EWorldInputEvent.DRAG_END, reason });
    this.unlock();

    if (this.resting !== null) {
      this.element.style.cursor = this.resting;
      this.resting = null;
    }
  }

  /**
   * Cancels the press while its button may still be held; it is ignored until released.
   */
  private cancel(): void {
    if (this.press) {
      this.endDrag(this.press, EWorldDragEndReason.CANCELLED);
      this.press.phase = EPressPhase.CANCELLED;
    }
  }

  private click(pointer: PointerEvent): void {
    const point: IRenderViewPoint = this.toPoint(pointer);
    const isSecond: boolean =
      this.clicked !== null &&
      pointer.timeStamp - this.clicked.time <= RENDER_DOUBLE_CLICK_TIME &&
      Math.hypot(point.x - this.clicked.x, point.y - this.clicked.y) <= RENDER_CLICK_SLOP;

    this.clicked = isSecond ? null : { time: pointer.timeStamp, x: point.x, y: point.y };

    if (!isSecond) {
      this.told.onClick?.({ isThrough: pointer.altKey, isToggling: pointer.ctrlKey || pointer.metaKey, point });
    }
  }

  /**
   * Records a drag's lock, and cancels the drag when Escape or another window takes the lock away.
   *
   * Every key is released too: WebView2 drops the key-ups of keys released around that Escape.
   */
  private readonly onPointerLockChange = (): void => {
    const press: Nullable<IPress> = this.press;

    if (press?.phase !== EPressPhase.DRAGGING) {
      return;
    }

    if (this.element.ownerDocument.pointerLockElement === this.element) {
      press.lock = EPressLock.LOCKED;
    } else if (press.lock === EPressLock.LOCKED) {
      this.cancel();
      this.send({ kind: EWorldInputEvent.RELEASE_ALL });
    }
  };

  private readonly listeners: Readonly<Record<string, (event: Event) => void>> = {
    // A viewport without the focus receives no key-ups, so every key is released.
    blur: (): void => {
      this.cancel();
      this.send({ kind: EWorldInputEvent.RELEASE_ALL });
    },
    // The secondary button's release opens a menu, unless its press or the one still held has travelled.
    contextmenu: (event: Event): void => {
      event.preventDefault();

      if (!this.isMenuWithheld && !this.press?.isTravelled) {
        this.send({ kind: EWorldInputEvent.CONTEXT_MENU });
      }

      this.isMenuWithheld = false;
    },
    keydown: (event: Event): void => {
      const key: KeyboardEvent = event as KeyboardEvent;

      // Alt modifies the scene's input, such as a pick, so it must not reach the window, where it opens the menu.
      if (key.key === "Alt") {
        key.stopPropagation();
      }

      // The renderer already holds a repeating key.
      if (!key.repeat) {
        this.send({ code: key.code, kind: EWorldInputEvent.KEY_DOWN });
      }
    },
    keyup: (event: Event): void => this.send({ code: (event as KeyboardEvent).code, kind: EWorldInputEvent.KEY_UP }),
    // A lost capture cancels the press, unless a pointer lock took it.
    lostpointercapture: (): void => {
      if (this.press && this.isUnlocked(this.press)) {
        this.cancel();
      }
    },
    pointercancel: (event: Event): void => {
      if (this.press?.pointerId === (event as PointerEvent).pointerId) {
        this.cancel();
        this.press = null;
      }
    },
    pointerdown: (event: Event): void => {
      const pointer: PointerEvent = event as PointerEvent;

      // A press on the scene must not select or drag text, which would take over the drag.
      event.preventDefault();
      clearWindowTextSelection();
      this.element.focus({ preventScroll: true });

      const buttons: WorldInputButtons = togglePointerButton(NO_POINTER_BUTTONS, pointer.button);

      // Follows one press at a time, of the first pointer: a second finger would fight it. Buttons a drag does not
      // report, such as back and forward, start none.
      if (
        !pointer.isPrimary ||
        (this.press && this.press.phase !== EPressPhase.CANCELLED) ||
        isNoPointerButton(buttons)
      ) {
        return;
      }

      this.element.setPointerCapture?.(pointer.pointerId);
      this.hovered = null;
      this.told.onHover?.(null);

      const press: IPress = {
        buttons,
        isTravelled: false,
        lastX: pointer.clientX,
        lastY: pointer.clientY,
        lock: EPressLock.NONE,
        modifiers: {
          altKey: pointer.altKey,
          ctrlKey: pointer.ctrlKey,
          metaKey: pointer.metaKey,
          shiftKey: pointer.shiftKey,
        },
        originX: pointer.clientX,
        originY: pointer.clientY,
        phase: EPressPhase.PENDING,
        pointerId: pointer.pointerId,
      };

      this.press = press;
      this.isMenuWithheld = false;

      // Only the main button clicks. Another drags at once, so the fly camera knows the secondary is held before it
      // moves.
      if (!isMainPointerButtonOnly(buttons)) {
        this.startDrag(press, pointer);
      }
    },
    // The viewport takes the focus without a click, and keeps it when the pointer leaves.
    pointerenter: (event: Event): void => {
      if (!this.press && canFocusViewportOnHover(event as PointerEvent)) {
        this.element.focus({ preventScroll: true });
      }
    },
    pointerleave: (): void => {
      if (!this.press) {
        this.hovered = null;
        this.told.onHover?.(null);
      }
    },
    pointermove: (event: Event): void => {
      const pointer: PointerEvent = event as PointerEvent;
      const press: Nullable<IPress> = this.press;

      if (!press) {
        this.hovered = this.toPoint(pointer);

        return;
      }

      if (pointer.pointerId !== press.pointerId) {
        return;
      }

      // A move with no button held ends a press whose release was lost. Not while locked: WebView2's raw lock reports
      // no buttons, and the release of a locked pointer always arrives.
      if (pointer.buttons === 0 && this.isUnlocked(press)) {
        this.endDrag(press, EWorldDragEndReason.RELEASED);
        this.press = null;

        return;
      }

      this.rebutton(press, pointer);

      switch (press.phase) {
        case EPressPhase.PENDING:
          if (this.isPastSlop(press, pointer)) {
            this.startDrag(press, pointer);
          }

          return;

        case EPressPhase.DRAGGING:
          this.track(press, pointer);

          return this.lockPast(press, pointer);

        case EPressPhase.CANCELLED:
          return;

        default:
          assertExhaustive(press.phase);
      }
    },
    pointerup: (event: Event): void => {
      const pointer: PointerEvent = event as PointerEvent;
      const press: Nullable<IPress> = this.press;

      if (press?.pointerId !== pointer.pointerId) {
        return;
      }

      this.press = null;
      this.isMenuWithheld = press.isTravelled;

      // Only a main-button press within the slop is still pending, so it is a click.
      if (press.phase === EPressPhase.PENDING) {
        this.click(pointer);
      }

      this.endDrag(press, EWorldDragEndReason.RELEASED);
    },
    wheel: (event: Event): void => {
      const wheel: WheelEvent = event as WheelEvent;

      event.preventDefault();
      this.send({
        deltaMode: wheel.deltaMode,
        deltaX: wheel.deltaX,
        deltaY: wheel.deltaY,
        kind: EWorldInputEvent.WHEEL,
      });
    },
  };
}
