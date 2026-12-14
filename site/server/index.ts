// Serves the calendar a reader subscribes to. The address says everything about
// it, so no one signs in and nothing is stored.
//
//   /lunario/calendar.ics?at=-12.04,-77.03&zone=America/Lima&city=Lima
//     &lang=es&topics=eclipses,meteors
//
// It also answers where a connection is, to pick the first city of a visit, and
// sends the explorer's old address to the first page.

// Wrangler gives a .wasm import as its compiled module.
import wasm from "../src/wasm/lunario_bg.wasm";
import { Calendar, Selection, feed, initSync } from "../src/wasm/lunario.js";

interface Context {
  waitUntil(work: Promise<unknown>): void;
}

const PATH = "/lunario/calendar.ics";
const HERE = "/lunario/here";
/** Calendar apps ask again every few hours; the events rarely change. */
const MAX_AGE = 12 * 60 * 60;
const CITY_LIMIT = 80;
const TOPICS_LIMIT = 200;

initSync({ module: wasm as WebAssembly.Module });

// Finding the events of a year takes a good part of a second.
const calendars = new Map<number, Calendar>();

function calendarOf(year: number): Calendar {
  let calendar = calendars.get(year);
  if (!calendar) {
    calendar = new Calendar(year);
    calendars.set(year, calendar);
  }
  return calendar;
}

/** The minutes a zone's clocks are ahead of UTC. Throws for an unknown zone. */
function offsetOf(zone: string): (instant: number) => number {
  const format = new Intl.DateTimeFormat("en-US", {
    timeZone: zone,
    timeZoneName: "longOffset",
  });
  return (instant) => {
    const name = format
      .formatToParts(instant)
      .find((part) => part.type === "timeZoneName")!.value;
    // `GMT-05:00`, or `GMT` alone for no offset.
    const [, sign, hours, minutes] = /([+-])(\d\d):(\d\d)/.exec(name) ?? [];
    if (!sign) return 0;
    return (sign === "-" ? -1 : 1) * (Number(hours) * 60 + Number(minutes));
  };
}

interface Wanted {
  latitude: number;
  longitude: number;
  zone: string;
  city: string;
  language: "es" | "en";
  topics: string;
}

/** What an address asks for, or the parameter that is wrong. */
function read(query: URLSearchParams): Wanted | string {
  const at = /^(-?\d{1,2}(?:\.\d+)?),(-?\d{1,3}(?:\.\d+)?)$/.exec(
    query.get("at") ?? "",
  );
  const latitude = Number(at?.[1]);
  const longitude = Number(at?.[2]);
  if (!at || Math.abs(latitude) > 90 || Math.abs(longitude) > 180) return "at";

  const zone = query.get("zone") ?? "";
  try {
    offsetOf(zone);
  } catch {
    return "zone";
  }

  const city = query.get("city") ?? "";
  if (!city || city.length > CITY_LIMIT || /\p{Cc}/u.test(city)) return "city";

  const topics = query.get("topics") ?? "";
  if (topics.length > TOPICS_LIMIT || !/^[a-z,-]*$/.test(topics))
    return "topics";

  const language = query.get("lang") === "en" ? "en" : "es";
  return { latitude, longitude, zone, city, language, topics };
}

function write(wanted: Wanted, year: number): string {
  for (const held of calendars.keys()) {
    if (held < year) {
      calendars.get(held)!.free();
      calendars.delete(held);
    }
  }
  const selection = new Selection(
    wanted.latitude,
    wanted.longitude,
    wanted.city,
    wanted.language,
    wanted.topics,
  );
  try {
    return feed(
      calendarOf(year),
      calendarOf(year + 1),
      selection,
      offsetOf(wanted.zone),
    );
  } finally {
    selection.free();
  }
}

/** Cloudflare's guess from the address, absent in some places. */
function here(request: Request): Response {
  const { latitude, longitude } =
    (request as { cf?: { latitude?: string; longitude?: string } }).cf ?? {};
  return Response.json(
    { latitude, longitude },
    { headers: { "Cache-Control": "private, no-store" } },
  );
}

async function serve(request: Request, context: Context): Promise<Response> {
  const url = new URL(request.url);
  if (url.pathname === HERE) return here(request);
  // The explorer was a page of its own; shared links still point there.
  if (/^\/lunario\/explore\/?$/.test(url.pathname))
    return Response.redirect(`${url.origin}/lunario/${url.search}`, 301);
  if (url.pathname !== PATH) return new Response("Not found", { status: 404 });
  if (request.method !== "GET" && request.method !== "HEAD")
    return new Response("Method not allowed", {
      status: 405,
      headers: { Allow: "GET, HEAD" },
    });

  const wanted = read(url.searchParams);
  if (typeof wanted === "string")
    return new Response(`Bad parameter: ${wanted}`, { status: 400 });

  const year = new Date().getUTCFullYear();
  // One entry for every spelling of the same calendar.
  const key = new URL(PATH, url);
  key.search = new URLSearchParams({
    ...wanted,
    latitude: String(wanted.latitude),
    longitude: String(wanted.longitude),
    year: String(year),
  }).toString();

  const cache = (caches as unknown as { default: Cache }).default;
  const cached = await cache.match(key);
  if (cached) return cached;

  const response = new Response(write(wanted, year), {
    headers: {
      "Content-Type": "text/calendar; charset=utf-8",
      "Content-Disposition": 'inline; filename="lunario.ics"',
      "Cache-Control": `public, max-age=${MAX_AGE}`,
    },
  });
  context.waitUntil(cache.put(key, response.clone()));
  return response;
}

export default {
  fetch: (request: Request, _env: unknown, context: Context) =>
    serve(request, context),
};
