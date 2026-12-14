import { asset } from "$app/paths";

type Asset = Parameters<typeof asset>[0];

/** The printed almanac, for the years the site was built with. */
export const almanac = (year: number) =>
  PDF_YEARS.includes(year)
    ? // SvelteKit types the files it can see, and the almanacs are generated.
      asset(String(`pdf/calendario-astronomico-${year}.pdf`) as Asset)
    : undefined;
