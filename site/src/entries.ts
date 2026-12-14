// The listed events as a calendar takes them, in a file or through an API.

import { calendar } from "./calendar.svelte";
import { isDateOnly } from "./events";
import type { Entry } from "./gcal";
import { advice } from "./text";

/** An event lasts as long as the place sees it, or marks its instant. */
export function listedEntries(): Entry[] {
  const { place, lang } = calendar;
  if (!place) return [];
  return calendar.shown.map((event) => {
    const sighting = isDateOnly(event)
      ? null
      : (calendar.sighting(event) ?? null);
    return {
      uid: `${event.id}@lunario.rising.sh`,
      start: sighting?.start ?? event.at,
      end: sighting?.end ?? event.at,
      title: event.title[lang],
      details: advice(event, sighting, place, lang),
    };
  });
}
