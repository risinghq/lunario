// What a button does to the browser.

import { calendar } from "./calendar.svelte";
import { isDateOnly } from "./events";
import { calendarFile } from "./ics";

export const canDownload = () =>
  calendar.status === "ready" && calendar.shown.length > 0;

export function download() {
  const { place, lang, year } = calendar;
  if (!place) return;
  const entries = calendar.shown.map((event) => ({
    event,
    sighting: isDateOnly(event) ? null : (calendar.sighting(event) ?? null),
  }));
  const file = new Blob([calendarFile(entries, place, lang)], {
    type: "text/calendar",
  });
  const link = document.createElement("a");
  link.href = URL.createObjectURL(file);
  link.download = `lunario-${year}.ics`;
  link.click();
  URL.revokeObjectURL(link.href);
}

export const reveal = () =>
  document.getElementById("explore")?.scrollIntoView();
