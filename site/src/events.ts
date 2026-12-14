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

export const categories = [
  "eclipses",
  "meteors",
  "moon",
  "encounters",
  "planets",
  "sun",
] as const;

export type Category = (typeof categories)[number];

/** Instants are Unix milliseconds and angles are degrees. */
export interface Event {
  /** Where the calendar holds it. The noons of a place are not in it. */
  index: number | null;
  id: string;
  at: number;
  kind: Kind;
  category: Category;
  /** Absent for an event that repeats another one, which the page leaves out. */
  topic?: string;
  /** A date in the calendar with nothing to look for in the sky. */
  dateOnly: boolean;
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
