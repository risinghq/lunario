// An iCalendar file (RFC 5545) with the events of a list.

import type { Event, Lang, Sighting } from "./events";
import type { Place } from "./place";
import { advice } from "./text";

const LINE_BYTES = 75;

const stamp = (instant: number) =>
  new Date(instant).toISOString().replace(/[-:]|\.\d{3}/g, "");

const escape = (value: string) =>
  value.replace(/[\;,]/g, "\\$&").replaceAll("\n", "\\n");

/** Breaks a line at 75 bytes, never inside a character. */
function fold(line: string): string {
  const encoder = new TextEncoder();
  let folded = "";
  let bytes = 0;
  for (const character of line) {
    const size = encoder.encode(character).length;
    if (bytes + size > LINE_BYTES) {
      folded += "\r\n ";
      bytes = 1;
    }
    folded += character;
    bytes += size;
  }
  return folded;
}

/** An event lasts as long as the place sees it, or marks its instant. */
export function calendarFile(
  entries: { event: Event; sighting: Sighting | null }[],
  place: Place,
  lang: Lang,
): string {
  const now = stamp(Date.now());
  const lines = entries.flatMap(({ event, sighting }) => [
    "BEGIN:VEVENT",
    `UID:${event.id}@lunario.rising.sh`,
    `DTSTAMP:${now}`,
    `DTSTART:${stamp(sighting?.start ?? event.at)}`,
    ...(sighting ? [`DTEND:${stamp(sighting.end)}`] : []),
    `SUMMARY:${escape(event.title[lang])}`,
    `DESCRIPTION:${escape(advice(event, sighting, place, lang))}`,
    "TRANSP:TRANSPARENT",
    "END:VEVENT",
  ]);
  return [
    "BEGIN:VCALENDAR",
    "VERSION:2.0",
    "PRODID:-//risinghq//lunario//EN",
    "CALSCALE:GREGORIAN",
    ...lines,
    "END:VCALENDAR",
  ]
    .map((line) => `${fold(line)}\r\n`)
    .join("");
}
