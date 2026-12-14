// The events of one year and what the place sees of each, as the worker
// answers.

import { linked } from "./address";
import type { Event, Sighting } from "./events";
import type { Place } from "./place";
import { load } from "./sky";
import type { Reply, Request } from "./worker";

export const FIRST_YEAR = 2000;
export const LAST_YEAR = 2060;

export type Status = "loading" | "computing" | "ready" | "failed";

/** `undefined` until the worker answers. */
export type Seen = Sighting | null | undefined;

const within = (year: number) =>
  Math.min(LAST_YEAR, Math.max(FIRST_YEAR, Math.trunc(year)));

class Dates {
  status = $state<Status>("loading");
  /** The part of the download that arrived. */
  progress = $state(0);
  events = $state.raw<Event[]>([]);
  /** Whether the drawings can ask the calculator for positions. */
  isLoaded = $state(false);

  #year = $state(
    within(Number(linked.get("year")) || new Date().getUTCFullYear()),
  );
  #sightings = $state.raw<Seen[]>([]);
  #worker: Worker | undefined;
  #request = 0;

  get year() {
    return this.#year;
  }

  set year(year: number) {
    this.#year = within(year);
  }

  async load() {
    this.status = "loading";
    const module = await load((part) => (this.progress = part));
    this.isLoaded = true;
    this.#worker = new Worker(new URL("./worker.ts", import.meta.url), {
      type: "module",
    });
    this.#worker.onmessage = ({ data }: MessageEvent<Reply>) =>
      this.#receive(data);
    this.#worker.onerror = (error) => this.fail(error.message);
    this.#worker.postMessage(module);
  }

  /** Asks for the year as the place sees it, from the instant on first. */
  compute({ latitude, longitude }: Place, from = NaN) {
    this.status = "computing";
    this.#sightings = [];
    this.#worker?.postMessage({
      id: ++this.#request,
      year: this.year,
      latitude,
      longitude,
      from: Number.isFinite(from) ? from : this.beginning(),
    } satisfies Request);
  }

  sighting(event: Event): Seen {
    return event.index === null ? null : this.#sightings[event.index];
  }

  /** The start of the year, or now when this is the year. */
  beginning(): number {
    const now = new Date();
    return now.getUTCFullYear() === this.year
      ? now.getTime()
      : Date.UTC(this.year, 0, 1);
  }

  fail(error: unknown) {
    console.error(error);
    this.status = "failed";
  }

  #receive(reply: Reply) {
    if (reply.id !== this.#request) return;
    switch (reply.type) {
      case "events":
        this.events = [...reply.events, ...reply.noons].sort(
          (a, b) => a.at - b.at,
        );
        break;
      case "sightings": {
        const sightings = [...this.#sightings];
        for (const [index, sighting] of reply.found) {
          sightings[index] = sighting;
        }
        this.#sightings = sightings;
        break;
      }
      case "done":
        this.status = "ready";
        break;
      case "failed":
        this.fail(reply.message);
    }
  }
}

export const dates = new Dates();
