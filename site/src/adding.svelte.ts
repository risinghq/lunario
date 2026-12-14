// The dialog that takes the list to the reader's calendar, and how far it got.

import { calendar } from "./calendar.svelte";
import { listedEntries } from "./entries";
import { addEntries } from "./gcal";
import { askAccess, prepare, Refused } from "./signin";

type Step =
  | { at: "choosing" }
  | { at: "signing" }
  | { at: "adding"; done: number; total: number }
  | { at: "added"; count: number; name: string; link: string }
  | { at: "failed"; why: "blocked" | "denied" | "other" };

/** Google Calendar on the month of the first date still to come. */
function monthLink(starts: number[]): string {
  const day = new Date(starts.find((start) => start >= Date.now()) ?? starts[0]!);
  return `https://calendar.google.com/calendar/r/month/${day.getFullYear()}/${day.getMonth() + 1}/1`;
}

class Adding {
  open = $state(false);
  step = $state.raw<Step>({ at: "choosing" });

  readonly isBusy = $derived(
    this.step.at === "signing" || this.step.at === "adding",
  );

  show() {
    if (!this.isBusy) this.step = { at: "choosing" };
    this.open = true;
    // A failure to load shows when the reader presses the button.
    prepare().catch(() => {});
  }

  async toGoogle() {
    const { place, lang } = calendar;
    const entries = listedEntries();
    if (!place || !entries.length) return;

    this.step = { at: "signing" };
    try {
      const token = await askAccess();
      const total = entries.length;
      const name = `lunario · ${place.name[lang]}`;
      this.step = { at: "adding", done: 0, total };
      await addEntries(
        token,
        {
          key: `${place.country}:${place.latitude},${place.longitude}`,
          name,
          zone: place.zone,
        },
        entries,
        (done) => (this.step = { at: "adding", done, total }),
      );
      const link = monthLink(entries.map((entry) => entry.start));
      this.step = { at: "added", count: total, name, link };
    } catch (error) {
      if (!(error instanceof Refused)) {
        console.error(error);
        this.step = { at: "failed", why: "other" };
      } else if (error.why === "closed") {
        this.step = { at: "choosing" };
      } else {
        this.step = { at: "failed", why: error.why };
      }
    }
  }
}

export const adding = new Adding();
