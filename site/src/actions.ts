// What a button does to the browser.

import { calendar } from "./calendar.svelte";
import { listedEntries } from "./entries";
import { calendarFile } from "./ics";

export const canAdd = () =>
  calendar.status === "ready" && calendar.shown.length > 0;

export function download() {
  const file = new Blob([calendarFile(listedEntries())], {
    type: "text/calendar",
  });
  const link = document.createElement("a");
  link.href = URL.createObjectURL(file);
  link.download = `lunario-${calendar.year}.ics`;
  link.click();
  URL.revokeObjectURL(link.href);
}

/** The printed almanac, for the years the site was built with. */
export const almanac = (year: number) =>
  PDF_YEARS.includes(year)
    ? `${import.meta.env.BASE_URL}pdf/calendario-astronomico-${year}.pdf`
    : undefined;

export const reveal = () =>
  document.getElementById("explore")?.scrollIntoView();
