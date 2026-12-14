// What the page shows: the place, the year, the event and the time.

import type { Category, Event, Lang, Sighting } from "./events";
import { categoryOf, identify, isDateOnly } from "./events";
import { guess, loadPlaces, nearest, type Place } from "./place";
import { load } from "./sky";
import { text } from "./text";
import type { Reply, Request } from "./worker";

export const FIRST_YEAR = 2000;
export const LAST_YEAR = 2060;
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

export const views = ["globe", "system", "calendar"] as const;
export type View = (typeof views)[number];

type Status = "loading" | "computing" | "ready" | "failed";

/** `undefined` until the worker answers. */
type Seen = Sighting | null | undefined;

const linked = new URLSearchParams(location.search);

const within = (year: number) =>
  Math.min(LAST_YEAR, Math.max(FIRST_YEAR, Math.trunc(year)));

const firstLang = (): Lang => {
  const asked = linked.get("lang") ?? navigator.language;
  return asked.startsWith("es") ? "es" : "en";
};

class Calendar {
  lang = $state<Lang>(firstLang());
  year = $state(
    within(Number(linked.get("year")) || new Date().getUTCFullYear()),
  );
  view = $state<View>(
    views.find((view) => view === linked.get("view")) ?? "globe",
  );
  status = $state<Status>("loading");
  /** The part of the download that arrived. */
  progress = $state(0);

  places = $state.raw<Place[]>([]);
  place = $state.raw<Place>();
  events = $state.raw<Event[]>([]);
  selected = $state.raw<Event>();
  hidden = $state.raw<ReadonlySet<Category>>(new Set());
  onlySeen = $state(false);

  readonly text = $derived(text[this.lang]);

  #sightings = $state.raw<Seen[]>([]);
  /** The time the reader moved the drawing to. */
  #moved = $state<number>();

  readonly shown = $derived(
    this.events.filter(
      (event) =>
        !this.hidden.has(categoryOf(event)) &&
        (!this.onlySeen || isDateOnly(event) || this.sighting(event)),
    ),
  );

  readonly time = $derived.by(() => {
    if (this.#moved !== undefined) return this.#moved;
    if (!this.selected) return Date.now();
    return this.sighting(this.selected)?.best ?? this.selected.at;
  });

  /** The times the drawing can show for the event. */
  readonly window = $derived.by((): [number, number] => {
    const event = this.selected;
    if (!event) return [0, 0];
    const sighting = this.sighting(event);
    const [start, end] = event.span
      ? [event.span[0] - 30 * MINUTE, event.span[1] + 30 * MINUTE]
      : [event.at - 12 * HOUR, event.at + 12 * HOUR];
    return [
      Math.min(start, (sighting?.start ?? start) - HOUR),
      Math.max(end, (sighting?.end ?? end) + HOUR),
    ];
  });

  /** The first event still to come that the place sees. */
  readonly upcoming = $derived.by(() => {
    const from = this.#beginning();
    return this.shown.find(
      (event) => event.at >= from && this.sighting(event),
    );
  });

  #worker: Worker | undefined;
  #request = 0;
  #wanted = linked.get("event");

  readonly isMoved = $derived(this.#moved !== undefined);

  async start() {
    this.status = "loading";
    try {
      const [module, places] = await Promise.all([
        load((part) => (this.progress = part)),
        loadPlaces(),
      ]);
      this.places = places;
      this.place = this.#linkedPlace(places) ?? guess(places);

      this.#worker = new Worker(new URL("./worker.ts", import.meta.url), {
        type: "module",
      });
      this.#worker.onmessage = ({ data }: MessageEvent<Reply>) =>
        this.#receive(data);
      this.#worker.onerror = (error) => this.#fail(error.message);
      this.#worker.postMessage(module);
      this.#ask(this.#wanted ? Date.parse(this.#wanted.slice(0, 10)) : NaN);
    } catch (error) {
      this.#fail(error);
    }
  }

  sighting(event: Event): Seen {
    return event.index === null ? null : this.#sightings[event.index];
  }

  select(event: Event) {
    this.selected = event;
    this.#moved = undefined;
  }

  /** The shown event before or after the selected one. */
  neighbour(turn: 1 | -1): Event | undefined {
    const at = this.selected ? this.shown.indexOf(this.selected) : -1;
    return at < 0 ? undefined : this.shown[at + turn];
  }

  step(turn: 1 | -1) {
    const event = this.neighbour(turn);
    if (event) this.select(event);
  }

  moveTo(instant: number | undefined) {
    this.#moved = instant;
  }

  goTo(place: Place) {
    if (place === this.place) return;
    this.place = place;
    this.#moved = undefined;
    this.#ask(this.selected?.at ?? NaN);
  }

  goNear(latitude: number, longitude: number) {
    this.goTo(nearest(this.places, latitude, longitude));
  }

  openYear(year: number) {
    this.year = within(year);
    this.selected = undefined;
    this.#moved = undefined;
    this.#ask(NaN);
  }

  toggle(category: Category) {
    const hidden = new Set(this.hidden);
    if (!hidden.delete(category)) hidden.add(category);
    this.hidden = hidden;
  }

  showAll() {
    this.hidden = new Set();
    this.onlySeen = false;
  }

  /** The address that opens this same screen. */
  link(): string {
    const query = new URLSearchParams({ lang: this.lang });
    query.set("year", String(this.year));
    if (this.place) {
      query.set("at", `${this.place.latitude},${this.place.longitude}`);
    }
    if (this.selected) query.set("event", this.selected.id);
    if (this.view !== "globe") query.set("view", this.view);
    return `?${query.toString().replaceAll("%2C", ",")}`;
  }

  #linkedPlace(places: Place[]): Place | undefined {
    const [latitude, longitude] = (linked.get("at") ?? "")
      .split(",")
      .map(Number);
    return latitude !== undefined &&
      longitude !== undefined &&
      Number.isFinite(latitude) &&
      Number.isFinite(longitude)
      ? nearest(places, latitude, longitude)
      : undefined;
  }

  /** The start of the year, or now when this is the year. */
  #beginning(): number {
    const now = new Date();
    return now.getUTCFullYear() === this.year
      ? now.getTime()
      : Date.UTC(this.year, 0, 1);
  }

  #ask(from: number) {
    const { latitude, longitude } = this.place!;
    this.status = "computing";
    this.#sightings = [];
    this.#worker?.postMessage({
      id: ++this.#request,
      year: this.year,
      latitude,
      longitude,
      from: Number.isFinite(from) ? from : this.#beginning(),
    } satisfies Request);
  }

  #receive(reply: Reply) {
    if (reply.id !== this.#request) return;
    switch (reply.type) {
      case "events":
        this.#open(reply.events, reply.noons);
        break;
      case "sightings": {
        const sightings = [...this.#sightings];
        for (const [index, sighting] of reply.found) {
          sightings[index] = sighting;
        }
        this.#sightings = sightings;
        if (!this.selected) this.#selectNext();
        break;
      }
      case "done":
        this.status = "ready";
        // The last events of the year may all be out of sight.
        if (!this.selected) {
          const from = this.#beginning();
          this.selected =
            this.events.find((event) => event.at >= from) ??
            this.events.at(-1);
        }
        break;
      case "failed":
        this.#fail(reply.message);
    }
  }

  #open(events: Event[], noons: number[]) {
    const overhead = noons.map((at): Event => {
      const event = {
        at,
        kind: "overhead_sun" as const,
        title: { es: text.es.overhead, en: text.en.overhead },
        objects: ["sun"],
      };
      return { ...event, id: identify(event), index: null };
    });
    this.events = [
      ...events.filter((event) => event.kind !== "closest_approach"),
      ...overhead,
    ].sort((a, b) => a.at - b.at);

    const id = this.selected?.id ?? this.#wanted;
    this.#wanted = null;
    this.selected = this.events.find((event) => event.id === id);
  }

  #selectNext() {
    const from = this.#beginning();
    const next = this.events.find(
      (event) => event.at >= from && this.sighting(event),
    );
    if (next) this.select(next);
  }

  #fail(error: unknown) {
    console.error(error);
    this.status = "failed";
  }
}

export const calendar = new Calendar();
