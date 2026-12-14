// Who is reading: their language and their city.

import { resolve } from "$app/paths";
import { linked } from "./address";
import type { Lang } from "./events";
import { guess, loadPlaces, nearest, type Place } from "./place";
import { text } from "./text";

/** The city the reader chose by name, kept on their device. */
const CHOSEN = "lunario.at";
/** A slow answer must not hold up the page. */
const HERE_TIMEOUT = 1500;

function firstLang(): Lang {
  const asked = linked.get("lang") ?? navigator.language;
  return asked.startsWith("es") ? "es" : "en";
}

function placeAt(places: Place[], at: string | null): Place | undefined {
  const [latitude, longitude] = (at ?? "").split(",").map(Number);
  return latitude !== undefined &&
    longitude !== undefined &&
    Number.isFinite(latitude) &&
    Number.isFinite(longitude)
    ? nearest(places, latitude, longitude)
    : undefined;
}

// Storage throws where the reader blocks it, and the site works without.
function chosen(): string | null {
  try {
    return localStorage.getItem(CHOSEN);
  } catch {
    return null;
  }
}

/** Where the connection is, as `latitude,longitude`. */
async function connection(): Promise<string | null> {
  try {
    // The Worker answers here, beside the pages.
    const response = await fetch(`${resolve("/")}here`, {
      signal: AbortSignal.timeout(HERE_TIMEOUT),
    });
    const { latitude, longitude } = await response.json();
    return latitude && longitude ? `${latitude},${longitude}` : null;
  } catch {
    return null;
  }
}

class Reader {
  lang = $state<Lang>(firstLang());
  places = $state.raw<Place[]>([]);
  place = $state.raw<Place>();

  readonly text = $derived(text[this.lang]);

  async load() {
    const places = await loadPlaces();
    this.places = places;
    // A time zone covers whole countries, so it is the last resort.
    this.place =
      placeAt(places, linked.get("at")) ??
      placeAt(places, chosen()) ??
      placeAt(places, await connection()) ??
      guess(places);
  }

  remember({ latitude, longitude }: Place) {
    try {
      localStorage.setItem(CHOSEN, `${latitude},${longitude}`);
    } catch {
      // The choice then lasts for this visit.
    }
  }
}

export const reader = new Reader();
