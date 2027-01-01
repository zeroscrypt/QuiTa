import type { ReparentReceipt, TabDeletion, TaskId } from "$lib/types";
import * as taskService from "$services/taskService";
import { taskStore } from "./taskStore.svelte";
import { tabStore } from "./tabStore.svelte";

/**
 * One undo window for two kinds of undoable move. Keeping them in one notice
 * is deliberate: two notices could be on screen at once, and the second would
 * silently take the first one's place.
 */
type UndoNotice =
  | {
      kind: "flatten";
      /** Seconds left before the undo is gone for good. */
      secondsLeft: number;
      totalSeconds: number;
      flattenedCount: number;
    }
  | {
      kind: "tab";
      secondsLeft: number;
      totalSeconds: number;
      taskCount: number;
    };

type PendingUndo =
  | {
      kind: "flatten";
      parentId: TaskId;
      secondsLeft: number;
      totalSeconds: number;
      receipt: ReparentReceipt;
      timer: ReturnType<typeof setInterval> | null;
    }
  | {
      kind: "tab";
      secondsLeft: number;
      totalSeconds: number;
      deletion: TabDeletion;
      timer: ReturnType<typeof setInterval> | null;
    };

const UNDO_SECONDS = 10;

export class UndoStore {
  /** Message with a countdown and an undo action, shown above the tabs. */
  undoNotice = $state<UndoNotice | null>(null);

  private pendingUndo: PendingUndo | null = null;

  /**
   * Announces a flattening move and starts the undo window.
   *
   * The countdown is the deadline: when it reaches zero the receipt is dropped
   * and the structure becomes permanent. Only one notice exists at a time —
   * a second move replaces the first and its undo.
   */
  announceFlatten(receipt: ReparentReceipt, parentId: TaskId): void {
    this.startUndo({
      kind: "flatten",
      parentId,
      secondsLeft: UNDO_SECONDS,
      totalSeconds: UNDO_SECONDS,
      receipt,
      timer: null,
    });
  }

  /**
   * Announces a tab deletion and starts its undo window.
   *
   * The tab comes back with exactly the tasks it took with it, so nothing has
   * to be reconstructed on the way out.
   */
  announceTabDeletion(deletion: TabDeletion): void {
    this.startUndo({
      kind: "tab",
      secondsLeft: UNDO_SECONDS,
      totalSeconds: UNDO_SECONDS,
      deletion,
      timer: null,
    });
  }

  /**
   * Starts the countdown and publishes the notice.
   *
   * The countdown is the deadline: when it reaches zero the receipt is dropped
   * and the move becomes permanent. Only one notice exists at a time — a second
   * move replaces the first and its undo.
   */
  private startUndo(pending: PendingUndo): void {
    this.expireUndo();
    this.pendingUndo = pending;
    this.publishUndo(pending.secondsLeft);

    pending.timer = setInterval(() => {
      const current = this.pendingUndo;
      if (!current) return;
      current.secondsLeft -= 1;
      if (current.secondsLeft <= 0) {
        this.expireUndo();
        return;
      }
      this.publishUndo(current.secondsLeft);
    }, 1000);
  }

  private publishUndo(secondsLeft: number): void {
    const pending = this.pendingUndo;
    if (!pending) return;
    this.undoNotice =
      pending.kind === "flatten"
        ? {
            kind: "flatten",
            secondsLeft,
            totalSeconds: pending.totalSeconds,
            flattenedCount: pending.receipt.flattened.length,
          }
        : {
            kind: "tab",
            secondsLeft,
            totalSeconds: pending.totalSeconds,
            taskCount: pending.deletion.taskIds.length,
          };
  }

  /** Takes back whichever move the notice is about. Safe to call twice. */
  async undo(): Promise<boolean> {
    const pending = this.pendingUndo;
    if (!pending || pending.timer === null) return false;
    clearInterval(pending.timer);
    pending.timer = null;
    // Cleared only once the undo actually went through. Doing it first meant a
    // failed call left the user with no way back and no explanation: the notice
    // was gone and the nesting had become permanent.
    try {
      if (pending.kind === "flatten") {
        await taskService.undoNest(pending.receipt);
      } else {
        await tabStore.restore(pending.deletion);
      }
    } catch (e) {
      if (this.pendingUndo === pending) this.startUndo(pending);
      taskStore.showError(e);
      return false;
    }
    if (this.pendingUndo === pending) this.clearUndo();
    await taskStore.load();
    return true;
  }

  private expireUndo(): void {
    const previous = this.pendingUndo;
    // A null timer means an undo is already in progress.
    if (previous?.kind === "tab" && previous.timer !== null) {
      void tabStore.finalize(previous.deletion)
        .then((evicted) => taskStore.announceEviction(evicted))
        .catch((e) => taskStore.showError(e));
    }
    this.clearUndo();
  }

  private clearUndo(): void {
    if (
      this.pendingUndo?.timer !== null &&
      this.pendingUndo?.timer !== undefined
    ) {
      clearInterval(this.pendingUndo.timer);
    }
    this.pendingUndo = null;
    this.undoNotice = null;
  }
}
