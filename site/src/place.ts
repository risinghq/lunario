import { asset } from "$app/paths";
import type { Lang } from "./events";

export interface Place {
  name: Record<Lang, string>;
  country: string;
  latitude: number;
  longitude: number;
  zone: string;
}

/** Every city, the largest first. */
export async function loadPlaces(): Promise<Place[]> {
  const response = await fetch(asset("places.txt"));
  if (!response.ok) throw new Error(`${response.status} places.txt`);
  const text = await response.text();

  return text
    .trimEnd()
    .split("\n")
    .map((line) => {
      const [name, spanish, country, latitude, longitude, zone] =
        line.split("\t") as [string, string, string, string, string, string];
      return {
        name: { en: name, es: spanish || name },
        country,
        latitude: Number(latitude),
        longitude: Number(longitude),
        zone,
      };
    });
}

const fold = (text: string) =>
  text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

const canonical = (zone: string) =>
  new Intl.DateTimeFormat("en", { timeZone: zone }).resolvedOptions().timeZone;

/** The city the reader is most likely in or near, from the device's zone. */
export function guess(places: Place[]): Place {
  const zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
  let near = places.filter((place) => place.zone === zone);
  if (!near.length) {
    const aliases = new Set(
      [...new Set(places.map((place) => place.zone))].filter(
        (other) => canonical(other) === zone,
      ),
    );
    near = places.filter((place) => aliases.has(place.zone));
  }
  const city = fold(zone.split("/").at(-1)!.replaceAll("_", " "));
  return (
    near.find((place) => fold(place.name.en) === city) ??
    near[0] ??
    places.find((place) => place.name.en === "Lima")!
  );
}

export function nearest(
  places: Place[],
  latitude: number,
  longitude: number,
): Place {
  const width = Math.cos((latitude * Math.PI) / 180);
  let best = places[0]!;
  let least = Infinity;
  for (const place of places) {
    const turn = Math.abs(place.longitude - longitude);
    const east = Math.min(turn, 360 - turn) * width;
    const distance = east ** 2 + (place.latitude - latitude) ** 2;
    if (distance < least) {
      best = place;
      least = distance;
    }
  }
  return best;
}

const countries: Record<Lang, Intl.DisplayNames> = {
  es: new Intl.DisplayNames("es", { type: "region" }),
  en: new Intl.DisplayNames("en", { type: "region" }),
};

export const countryOf = (place: Place, lang: Lang) =>
  countries[lang].of(place.country) ?? place.country;

/** Most places one country takes in an answer, so city names still show. */
const OF_COUNTRY = 5;

/**
 * The country the query names: the one with that whole name, else the only one
 * whose name it begins. "san" begins several, so it names none.
 */
function countryNamed(places: Place[], wanted: string) {
  const begun = new Set<string>();
  for (const code of new Set(places.map((place) => place.country))) {
    for (const lang of ["es", "en"] as const) {
      const name = fold(countries[lang].of(code) ?? code);
      if (name === wanted) return { code, whole: true };
      if (name.startsWith(wanted)) begun.add(code);
    }
  }
  const [code, ...others] = begun;
  return code && !others.length ? { code, whole: false } : undefined;
}

/**
 * The largest cities of the country the query names, then cities by the start of
 * their name, then by the start of a later word.
 */
export function search(places: Place[], query: string, limit = 8): Place[] {
  const wanted = fold(query.trim());
  if (!wanted) return places.slice(0, limit);

  const country = countryNamed(places, wanted);
  const room = country?.whole ? limit : OF_COUNTRY;

  const inside: Place[] = [];
  const first: Place[] = [];
  const later: Place[] = [];
  for (const place of places) {
    const names = [fold(place.name.en), fold(place.name.es)];
    if (inside.length < room && place.country === country?.code)
      inside.push(place);
    else if (names.some((name) => name.startsWith(wanted))) first.push(place);
    else if (names.some((name) => name.includes(` ${wanted}`)))
      later.push(place);
  }
  return [...inside, ...first, ...later].slice(0, limit);
}
