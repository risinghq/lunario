// What the reader subscribes to, and the addresses that hand that calendar to
// an app. The feed itself is served by `server/index.ts`.

import { resolve } from "$app/paths";
import { linked, queryString } from "./address";
import { dates } from "./dates.svelte";
import { reader } from "./reader.svelte";
import { offered } from "./sky";

class Subscription {
  /** The slugs the reader chose, once they differ from the highlights. */
  #chosen = $state.raw<ReadonlySet<string> | undefined>(
    linked.get("topics") === null
      ? undefined
      : new Set(linked.get("topics")!.split(",")),
  );

  has(slug: string): boolean {
    return (
      this.#chosen?.has(slug) ??
      offered.some((topic) => topic.slug === slug && topic.highlighted)
    );
  }

  toggle(slug: string) {
    const chosen = new Set(this.#slugs());
    if (!chosen.delete(slug)) chosen.add(slug);
    const isDefault = offered.every(
      (topic) => chosen.has(topic.slug) === topic.highlighted,
    );
    this.#chosen = isDefault ? undefined : chosen;
  }

  /** What the page's address keeps: nothing for the highlights. */
  get param(): string | undefined {
    return this.#chosen && [...this.#chosen].join(",");
  }

  /** How many dates of the dates' year each topic puts in the calendar. */
  readonly counts = $derived.by(() => {
    const counts = new Map<string, number>();
    for (const event of dates.events) {
      if (!event.topic) continue;
      if (!event.dateOnly && !dates.sighting(event)) continue;
      counts.set(event.topic, (counts.get(event.topic) ?? 0) + 1);
    }
    return counts;
  });

  readonly total = $derived(
    this.#slugs().reduce((sum, slug) => sum + (this.counts.get(slug) ?? 0), 0),
  );

  /** The calendar's address, unless nothing is chosen. */
  get feed(): string | undefined {
    const { place, lang } = reader;
    const topics = this.#slugs();
    if (!place || !topics.length) return;
    const query = queryString({
      at: `${place.latitude},${place.longitude}`,
      zone: place.zone,
      city: place.name[lang],
      lang,
      topics: topics.join(","),
    });
    const root = resolve("/").replace(/\/?$/, "/");
    return new URL(`${root}calendar.ics${query}`, location.origin).href;
  }

  /** The links that subscribe an app to the feed. */
  get links() {
    const { feed } = this;
    const { place, lang } = reader;
    if (!feed || !place) return;
    const webcal = feed.replace(/^https?:/, "webcal:");
    const name = `lunario · ${place.name[lang]}`;
    return {
      feed,
      apple: webcal,
      google: `https://calendar.google.com/calendar/r?cid=${encodeURIComponent(webcal)}`,
      outlook: `https://outlook.live.com/calendar/0/addfromweb?url=${encodeURIComponent(feed)}&name=${encodeURIComponent(name)}`,
    };
  }

  #slugs(): string[] {
    return offered.map((topic) => topic.slug).filter((slug) => this.has(slug));
  }
}

export const subscription = new Subscription();
