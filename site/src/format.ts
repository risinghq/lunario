// Dates, hours and numbers for a language and a time zone.

import type { Lang } from "./events";

/** The reader's own variant of the language, such as `es-PE`. */
function localeFor(lang: Lang): string {
  return (
    navigator.languages.find((tag) => tag.split("-")[0] === lang) ?? lang
  );
}

const cache = new Map<string, Intl.DateTimeFormat>();

function formatter(
  lang: Lang,
  zone: string,
  options: Intl.DateTimeFormatOptions,
): Intl.DateTimeFormat {
  const key = lang + zone + JSON.stringify(options);
  let found = cache.get(key);
  if (!found) {
    found = new Intl.DateTimeFormat(localeFor(lang), {
      ...options,
      timeZone: zone,
    });
    cache.set(key, found);
  }
  return found;
}

export const time = (instant: number, lang: Lang, zone: string) =>
  formatter(lang, zone, {
    hour: "numeric",
    minute: "2-digit",
    hourCycle: "h23",
  }).format(instant);

export const longDate = (instant: number, lang: Lang, zone: string) =>
  formatter(lang, zone, {
    weekday: "long",
    day: "numeric",
    month: "long",
    year: "numeric",
  }).format(instant);

export const shortDate = (instant: number, lang: Lang, zone: string) =>
  formatter(lang, zone, { day: "numeric", month: "short" }).format(instant);

export const weekday = (instant: number, lang: Lang, zone: string) =>
  formatter(lang, zone, { weekday: "short" }).format(instant);

/** The offset from UTC, such as `GMT-5`. */
export const offset = (instant: number, lang: Lang, zone: string) =>
  formatter(lang, zone, { timeZoneName: "shortOffset" })
    .formatToParts(instant)
    .find((part) => part.type === "timeZoneName")!.value;

export const monthName = (
  month: number,
  lang: Lang,
  width: "long" | "short" | "narrow" = "long",
) => formatter(lang, "UTC", { month: width }).format(Date.UTC(2001, month, 1));

export interface Day {
  year: number;
  /** From 0. */
  month: number;
  day: number;
}

const days = new Map<string, Intl.DateTimeFormat>();

/** The date on a place's calendar. */
export function dayIn(instant: number, zone: string): Day {
  let format = days.get(zone);
  if (!format) {
    format = new Intl.DateTimeFormat("en-u-ca-gregory", {
      timeZone: zone,
      year: "numeric",
      month: "numeric",
      day: "numeric",
    });
    days.set(zone, format);
  }
  const parts = format.formatToParts(instant);
  const value = (type: string) =>
    Number(parts.find((part) => part.type === type)!.value);
  return { year: value("year"), month: value("month") - 1, day: value("day") };
}

export const sameDay = (a: number, b: number, zone: string) => {
  const [one, other] = [dayIn(a, zone), dayIn(b, zone)];
  return (
    one.year === other.year && one.month === other.month && one.day === other.day
  );
};

export const number = (value: number, lang: Lang, digits = 0) =>
  new Intl.NumberFormat(localeFor(lang), {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  }).format(value);

export const percent = (part: number, lang: Lang) =>
  new Intl.NumberFormat(localeFor(lang), {
    style: "percent",
    maximumFractionDigits: 0,
  }).format(part);

/** Degrees, or arcminutes below one degree. */
export const angle = (degrees: number, lang: Lang) =>
  degrees < 1
    ? `${number(degrees * 60, lang)}′`
    : `${number(degrees, lang, 1)}°`;
