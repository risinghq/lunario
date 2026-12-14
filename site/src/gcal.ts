// The Google Calendar API, for the calendars this app made.

const API = "https://www.googleapis.com/calendar/v3/calendars";
const AT_ONCE = 4;
const TRIES = 6;

export interface Target {
  /** One calendar per key: the browser remembers which. */
  key: string;
  name: string;
  zone: string;
}

export interface Entry {
  uid: string;
  start: number;
  end: number;
  title: string;
  details: string;
}

class ApiError extends Error {
  /** Google refuses requests that come too fast, as a 429 or a 403. */
  readonly limited: boolean;

  constructor(
    readonly status: number,
    body: string,
  ) {
    super(`Google Calendar ${status}: ${body}`);
    this.limited =
      status === 429 || (status === 403 && /rateLimitExceeded/i.test(body));
  }
}

async function call(
  token: string,
  method: string,
  url: string,
  body?: object,
): Promise<{ id: string }> {
  for (let attempt = 1; ; attempt++) {
    const response = await fetch(url, {
      method,
      headers: {
        Authorization: `Bearer ${token}`,
        "Content-Type": "application/json",
      },
      body: body && JSON.stringify(body),
    });
    if (response.ok) return response.json();

    const error = new ApiError(response.status, await response.text());
    const busy = error.limited || error.status >= 500;
    if (!busy || attempt === TRIES) throw error;
    // Jitter keeps the parallel requests from coming back together.
    const wait = 500 * 2 ** attempt * (0.5 + Math.random());
    await new Promise((wake) => setTimeout(wake, wait));
  }
}

const gone = (error: unknown) =>
  error instanceof ApiError &&
  !error.limited &&
  [403, 404, 410].includes(error.status);

/**
 * The calendar for the target, made on first use. The permission cannot list
 * calendars, so another browser makes its own.
 */
async function calendarFor(token: string, target: Target) {
  const slot = `lunario.calendar.${target.key}`;
  const known = localStorage.getItem(slot);
  if (known) {
    try {
      await call(token, "GET", `${API}/${encodeURIComponent(known)}`);
      return { id: known, made: false };
    } catch (error) {
      // Deleted by the reader, or made under another account.
      if (!gone(error)) throw error;
    }
  }
  const { id } = await call(token, "POST", API, {
    summary: target.name,
    timeZone: target.zone,
  });
  localStorage.setItem(slot, id);
  return { id, made: true };
}

/** An event id takes the letters a to v and digits, which hex is within. */
const eventId = (uid: string) =>
  Array.from(new TextEncoder().encode(uid), (byte) =>
    byte.toString(16).padStart(2, "0"),
  ).join("");

/** Adds an event, or brings the one added before up to date. */
async function put(
  token: string,
  events: string,
  entry: Entry,
  fresh: boolean,
) {
  const id = eventId(entry.uid);
  const event = {
    id,
    status: "confirmed",
    summary: entry.title,
    description: entry.details,
    start: { dateTime: new Date(entry.start).toISOString() },
    end: { dateTime: new Date(entry.end).toISOString() },
    transparency: "transparent",
  };
  const insert = () => call(token, "POST", events, event);
  const update = () => call(token, "PUT", `${events}/${id}`, event);
  // The likelier request goes first, since each one counts against the limit.
  // The status is how Google says the other one was needed.
  const [likely, other, status] = fresh
    ? [insert, update, 409]
    : [update, insert, 404];
  try {
    await likely();
  } catch (error) {
    if (!(error instanceof ApiError && error.status === status)) throw error;
    await other();
  }
}

export async function addEntries(
  token: string,
  target: Target,
  entries: Entry[],
  progress: (done: number) => void,
) {
  const calendar = await calendarFor(token, target);
  const events = `${API}/${encodeURIComponent(calendar.id)}/events`;
  let next = 0;
  let done = 0;
  let failed = false;
  const work = async () => {
    while (!failed && next < entries.length) {
      try {
        await put(token, events, entries[next++]!, calendar.made);
      } catch (error) {
        failed = true;
        throw error;
      }
      progress(++done);
    }
  };
  await Promise.all(Array.from({ length: AT_ONCE }, work));
}
