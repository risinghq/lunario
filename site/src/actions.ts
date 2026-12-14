// What a button does to the browser.

import { asset } from "$app/paths";
import { calendar } from "./calendar.svelte";

type Asset = Parameters<typeof asset>[0];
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
    ? // SvelteKit types the files it can see, and the almanacs are generated.
      asset(String(`pdf/calendario-astronomico-${year}.pdf`) as Asset)
    : undefined;
