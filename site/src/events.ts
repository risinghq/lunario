export type Lang = "es" | "en";

export type Kind =
  | "closest_approach"
  | "conjunction"
  | "earth_apsis"
  | "greatest_elongation"
  | "lunar_eclipse"
  | "meteor_shower"
  | "moon_apsis"
  | "moon_phase"
  | "occultation"
  | "opposition"
  | "overhead_sun"
  | "season"
  | "solar_conjunction"
  | "solar_eclipse";

export type LonLat = [number, number];

export interface Path {
  middle: LonLat[];
  edges: [LonLat[], LonLat[]];
}

/** Instants are Unix milliseconds and angles are degrees. */
export interface Event {
  /** Where the calendar holds it. The noons of a place are not in it. */
  index: number | null;
  id: string;
  at: number;
  kind: Kind;
  title: Record<Lang, string>;
  objects: string[];
  span?: [number, number];
  variant?: string;
  distanceKm?: number;
  separation?: number;
  rate?: number;
  /** Right ascension and declination. */
  radiant?: [number, number];
  path?: Path;
}

export interface Sighting {
  start: number;
  end: number;
  best: number;
  altitude: number;
  azimuth: number;
  /** Part of the diameter covered, for an eclipse. */
  magnitude: number | null;
}

export const categories = [
  "eclipses",
  "meteors",
  "moon",
  "encounters",
  "planets",
  "sun",
] as const;

export type Category = (typeof categories)[number];

const category: Record<Kind, Category> = {
  solar_eclipse: "eclipses",
  lunar_eclipse: "eclipses",
  meteor_shower: "meteors",
  moon_phase: "moon",
  moon_apsis: "moon",
  closest_approach: "encounters",
  conjunction: "encounters",
  occultation: "encounters",
  opposition: "planets",
  greatest_elongation: "planets",
  solar_conjunction: "planets",
  season: "sun",
  earth_apsis: "sun",
  overhead_sun: "sun",
};

export const categoryOf = (event: Event) => category[event.kind];

/** A date in the calendar with nothing to look for in the sky. */
export function isDateOnly(event: Event): boolean {
  return (
    event.kind === "season" ||
    event.kind === "earth_apsis" ||
    event.kind === "overhead_sun" ||
    event.kind === "solar_conjunction" ||
    (event.kind === "moon_phase" && event.variant?.startsWith("new") === true)
  );
}

export function identify(event: Omit<Event, "id" | "index">): string {
  const day = new Date(event.at).toISOString().slice(0, 10);
  // A shower has no objects, and two can peak on one day.
  const what = event.objects.length
    ? event.objects
    : [event.title.en.split(" ").at(-1)!.toLowerCase()];
  return [day, event.kind, ...what].join("-").replaceAll("_", "-");
}
