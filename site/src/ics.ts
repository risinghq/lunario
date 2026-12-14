// An iCalendar file (RFC 5545) with the events of a list.

import type { Entry } from "./gcal";

const LINE_BYTES = 75;

const stamp = (instant: number) =>
  new Date(instant).toISOString().replace(/[-:]|\.\d{3}/g, "");

const escape = (value: string) =>
  value.replace(/[\\;,]/g, "\\$&").replaceAll("\n", "\\n");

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

export function calendarFile(entries: Entry[]): string {
  const now = stamp(Date.now());
  const lines = entries.flatMap(({ uid, start, end, title, details }) => [
    "BEGIN:VEVENT",
    `UID:${uid}`,
    `DTSTAMP:${now}`,
    `DTSTART:${stamp(start)}`,
    // An end has to come after its start; an instant has none.
    ...(end > start ? [`DTEND:${stamp(end)}`] : []),
    `SUMMARY:${escape(title)}`,
    `DESCRIPTION:${escape(details)}`,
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
