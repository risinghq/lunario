// Finds the events of a year and what a place sees of each one. The sightings
// of a year take about a second, so they go out in parts, and a new request
// stops the one before it.

import type { Event, Sighting } from "./events";
import { Calendar, initSync } from "./wasm/lunario.js";

export interface Request {
  id: number;
  year: number;
  latitude: number;
  longitude: number;
  /** The sightings after this instant come first. */
  from: number;
}

export type Reply = { id: number } & (
  | { type: "events"; events: Event[]; noons: Event[] }
  | { type: "sightings"; found: [index: number, sighting: Sighting | null][] }
  | { type: "done" }
  | { type: "failed"; message: string }
);

const PART_MS = 60;

let year: { number: number; calendar: Calendar; events: Event[] } | undefined;
let latest = 0;

const reply = (message: Reply) => postMessage(message);

function open(number: number) {
  if (year?.number === number) return year;
  const calendar = new Calendar(number);
  year?.calendar.free();

  const entries = JSON.parse(calendar.events()) as Omit<Event, "index">[];
  const events = entries.flatMap((entry, index): Event[] => {
    if (!entry.topic) return [];
    const event: Event = { ...entry, index };
    if (entry.kind === "solar_eclipse") {
      event.path = JSON.parse(calendar.path(index)) ?? undefined;
    }
    return [event];
  });
  year = { number, calendar, events };
  return year;
}

async function answer(request: Request) {
  const { id, latitude, longitude, from } = request;
  const { calendar, events } = open(request.year);
  const overhead = JSON.parse(
    calendar.overhead(latitude, longitude),
  ) as Omit<Event, "index">[];
  const noons = overhead.map((entry): Event => ({ ...entry, index: null }));
  reply({ id, type: "events", events, noons });

  const first = events.findIndex((event) => event.at >= from);
  const order =
    first < 0 ? events : [...events.slice(first), ...events.slice(0, first)];

  let found: [number, Sighting | null][] = [];
  let began = performance.now();
  for (const { index } of order) {
    if (index === null) continue;
    const sighting = calendar.sighting(index, latitude, longitude);
    found.push([index, JSON.parse(sighting)]);
    if (performance.now() - began < PART_MS) continue;

    reply({ id, type: "sightings", found });
    found = [];
    // Lets a newer request in.
    await new Promise((resolve) => setTimeout(resolve));
    if (latest !== id) return;
    began = performance.now();
  }
  reply({ id, type: "sightings", found });
  reply({ id, type: "done" });
}

addEventListener(
  "message",
  ({ data }: MessageEvent<WebAssembly.Module | Request>) => {
    if (data instanceof WebAssembly.Module) {
      initSync({ module: data });
      return;
    }
    latest = data.id;
    answer(data).catch((error: unknown) =>
      reply({ id: data.id, type: "failed", message: String(error) }),
    );
  },
);
