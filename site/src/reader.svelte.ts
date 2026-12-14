// Who is reading: their language and their city.

import { linked } from "./address";
import type { Lang } from "./events";
import { guess, loadPlaces, nearest, type Place } from "./place";
import { text } from "./text";

function firstLang(): Lang {
  const asked = linked.get("lang") ?? navigator.language;
  return asked.startsWith("es") ? "es" : "en";
}

function linkedPlace(places: Place[]): Place | undefined {
  const [latitude, longitude] = (linked.get("at") ?? "").split(",").map(Number);
  return latitude !== undefined &&
    longitude !== undefined &&
    Number.isFinite(latitude) &&
    Number.isFinite(longitude)
    ? nearest(places, latitude, longitude)
    : undefined;
}

class Reader {
  lang = $state<Lang>(firstLang());
  places = $state.raw<Place[]>([]);
  place = $state.raw<Place>();

  readonly text = $derived(text[this.lang]);

  async load() {
    this.places = await loadPlaces();
    this.place = linkedPlace(this.places) ?? guess(this.places);
  }
}

export const reader = new Reader();
