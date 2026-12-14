// What the reader chose to see: the event, the filters, the time and the
// drawing. It reads the city and the year's events for the components.

import { resolve } from "$app/paths";
import { linked, queryString } from "./address";
import { dates } from "./dates.svelte";
import type { Category, Event, Lang } from "./events";
import { nearest, type Place } from "./place";
import { reader } from "./reader.svelte";
import { subscription } from "./subscription.svelte";

export { FIRST_YEAR, LAST_YEAR } from "./dates.svelte";

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

export const views = ["globe", "system", "calendar"] as const;
export type View = (typeof views)[number];

export type Route = "/" | "/dates" | "/subscribe" | "/about";

class Calendar {
  view = $state<View>(
    views.find((view) => view === linked.get("view")) ?? "globe",
  );
  hidden = $state.raw<ReadonlySet<Category>>(new Set());
  onlySeen = $state(false);

  /** The id of the event the reader asked for. */
  #picked = $state(linked.get("event") ?? undefined);
  /** The time the reader moved the drawing to. */
  #moved = $state<number>();

  /** The picked event, else the next one the place sees. */
  readonly selected = $derived.by((): Event | undefined => {
    const picked = dates.events.find((event) => event.id === this.#picked);
    if (picked) return picked;
    const from = dates.beginning();
    const ahead = dates.events.filter((event) => event.at >= from);
    const next = ahead.find((event) => dates.sighting(event));
    if (next || dates.status !== "ready") return next;
    // The last events of the year may all be out of sight.
    return ahead[0] ?? dates.events.at(-1);
  });

  readonly shown = $derived(
    dates.events.filter(
      (event) =>
        !this.hidden.has(event.category) &&
        (!this.onlySeen || event.dateOnly || dates.sighting(event)),
    ),
  );

  /** The shown events still to come that the place sees. */
  readonly coming = $derived.by(() => {
    const from = dates.beginning();
    return this.shown.filter(
      (event) => event.at >= from && dates.sighting(event),
    );
  });

  readonly time = $derived.by(() => {
    if (this.#moved !== undefined) return this.#moved;
    if (!this.selected) return Date.now();
    return dates.sighting(this.selected)?.best ?? this.selected.at;
  });

  /** The times the drawing can show for the event. */
  readonly window = $derived.by((): [number, number] => {
    const event = this.selected;
    if (!event) return [0, 0];
    const sighting = dates.sighting(event);
    const [start, end] = event.span
      ? [event.span[0] - 30 * MINUTE, event.span[1] + 30 * MINUTE]
      : [event.at - 12 * HOUR, event.at + 12 * HOUR];
    return [
      Math.min(start, (sighting?.start ?? start) - HOUR),
      Math.max(end, (sighting?.end ?? end) + HOUR),
    ];
  });

  readonly isMoved = $derived(this.#moved !== undefined);

  get lang(): Lang {
    return reader.lang;
  }

  set lang(lang: Lang) {
    reader.lang = lang;
  }

  get text() {
    return reader.text;
  }

  get place() {
    return reader.place;
  }

  get places() {
    return reader.places;
  }

  get year() {
    return dates.year;
  }

  get status() {
    return dates.status;
  }

  /** The city list and the calculator arrive in either order. */
  get canDraw() {
    return dates.isLoaded && reader.place !== undefined;
  }

  get progress() {
    return dates.progress;
  }

  get events() {
    return dates.events;
  }

  async start() {
    try {
      await Promise.all([dates.load(), reader.load()]);
      // A linked event's id begins with its day.
      dates.compute(reader.place!, Date.parse(this.#picked?.slice(0, 10) ?? ""));
    } catch (error) {
      dates.fail(error);
    }
  }

  sighting(event: Event) {
    return dates.sighting(event);
  }

  select(event: Event) {
    this.#picked = event.id;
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
    if (place === reader.place) return;
    const at = this.selected?.at;
    this.#picked = this.selected?.id;
    this.#moved = undefined;
    reader.place = place;
    dates.compute(place, at);
  }

  /** A city chosen by name is the one to open with next time. */
  choose(place: Place) {
    reader.remember(place);
    this.goTo(place);
  }

  goNear(latitude: number, longitude: number) {
    this.goTo(nearest(reader.places, latitude, longitude));
  }

  openYear(year: number) {
    dates.year = year;
    this.#picked = undefined;
    this.#moved = undefined;
    dates.compute(reader.place!);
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

  /** What a route's address holds: the city, the year and what is open. */
  query(route: Route): string {
    const { place } = reader;
    const drawing = route === "/";
    return queryString({
      lang: reader.lang,
      year: String(dates.year),
      at: place && `${place.latitude},${place.longitude}`,
      // Only a picked event, so that a kept address moves on with the sky.
      event: drawing ? this.#picked : undefined,
      view: drawing && this.view !== "globe" ? this.view : undefined,
      topics: route === "/subscribe" ? subscription.param : undefined,
    });
  }

  href(route: Route): string {
    return resolve(route) + this.query(route);
  }
}

export const calendar = new Calendar();
