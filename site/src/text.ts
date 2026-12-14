// The words of the page. An event brings its own title.

import type { Category, Event, Lang, Sighting } from "./events";
import { isDateOnly } from "./events";
import { percent, sameDay, shortDate, time } from "./format";
import type { Place } from "./place";

export const objectNames: Record<Lang, Record<string, string>> = {
  es: {
    sun: "Sol",
    moon: "Luna",
    earth: "Tierra",
    mercury: "Mercurio",
    venus: "Venus",
    mars: "Marte",
    jupiter: "Júpiter",
    saturn: "Saturno",
    uranus: "Urano",
    neptune: "Neptuno",
    aldebaran: "Aldebarán",
    pollux: "Pólux",
    regulus: "Régulo",
    spica: "Espiga",
    antares: "Antares",
  },
  en: {
    sun: "Sun",
    moon: "Moon",
    earth: "Earth",
    mercury: "Mercury",
    venus: "Venus",
    mars: "Mars",
    jupiter: "Jupiter",
    saturn: "Saturn",
    uranus: "Uranus",
    neptune: "Neptune",
    aldebaran: "Aldebaran",
    pollux: "Pollux",
    regulus: "Regulus",
    spica: "Spica",
    antares: "Antares",
  },
};

const es = {
  title: "Calendario astronómico",
  tagline: "El cielo de tu ciudad, fecha por fecha.",
  nav: { explore: "Explorar", dates: "Fechas", questions: "Preguntas" },
  add: "Agregar a tu calendario",
  heroTitle: (place?: string) =>
    place
      ? `El cielo de ${place}, fecha por fecha.`
      : "Tu cielo, fecha por fecha.",
  heroSub: (year: number) =>
    `Eclipses, lluvias de meteoros, lunas y planetas de ${year}. Elige tu ciudad y mira cuándo salir y hacia dónde mirar.`,
  next: "Lo que sigue",
  eventsTitle: (year: number) => `Todo lo que pasa en ${year}`,
  eventsLead: (place: string) =>
    `Toca una fecha para verla en el dibujo. Las horas son las de ${place}.`,
  previousEvent: "Evento anterior",
  nextEvent: "Evento siguiente",
  questionsTitle: "Preguntas",
  questions: [
    [
      "¿Qué tan exacto es?",
      "Comparado con el Calendario Astronómico 2026 impreso, las estaciones y las fases de la Luna coinciden dentro de un minuto, y el máximo de los eclipses dentro de 3 segundos.",
    ],
    [
      "¿De dónde salen los números?",
      "Las posiciones vienen de DE440, la efeméride del JPL de la NASA. Tu navegador calcula cada fecha cuando abres la página. Ningún servidor guarda una lista.",
    ],
    [
      "¿Por qué cambian las horas entre ciudades?",
      "Un evento ocurre en un solo instante, pero cada ciudad tiene su horario y su horizonte. La hora que ves es cuando conviene mirar desde la tuya.",
    ],
    [
      "¿Puedo ponerlo en mi calendario?",
      "Sí. Puedes agregarlo directo a Google Calendar con tu cuenta, o descargar un archivo .ics para Apple u Outlook. Van los eventos que muestre tu lista.",
    ],
  ] as [string, string][],
  methodLink: "Cómo se calcula",
  closeTitle: "Que no se te pase el próximo.",
  otherLanguage: "English",
  place: "Lugar",
  searchPlace: "Busca una ciudad",
  noPlace: "No hay ninguna ciudad con ese nombre. Prueba con una más grande.",
  previousYear: "Año anterior",
  nextYear: "Año siguiente",
  year: "Año",
  filter: "Qué mostrar",
  onlySeen: (place: string) => `Solo lo que se ve desde ${place}`,
  noEvents: "Ningún evento coincide con lo que elegiste.",
  showAll: "Mostrar todo",
  count: (count: number) => (count === 1 ? "1 evento" : `${count} eventos`),
  addSummary: (count: number, year: number, place: string) =>
    `${count === 1 ? "1 evento" : `${count} eventos`} de ${year} para ${place}: los que muestra tu lista. Fíltrala para llevar menos.`,
  toGoogle: "Agregar a Google Calendar",
  googleNote:
    "Crea un calendario nuevo en tu cuenta, y lunario solo puede tocar ese. Nada pasa por nuestros servidores.",
  privacy: "Privacidad",
  waiting: "Esperando a Google…",
  addingEvents: (done: number, total: number) =>
    `Agregando ${done} de ${total}`,
  added: (count: number, name: string) =>
    `Listo. El calendario «${name}» tiene ${count === 1 ? "1 evento" : `${count} eventos`}.`,
  openGoogle: "Abrir Google Calendar",
  addFailed: {
    blocked:
      "El navegador bloqueó la ventana de Google. Permite las ventanas emergentes y vuelve a intentarlo.",
    denied:
      "Falta el permiso para crear el calendario. Vuelve a intentarlo y márcalo en la ventana de Google.",
    other:
      "No se pudo terminar. Vuelve a intentarlo: los eventos no se duplican.",
  },
  file: "Descargar archivo .ics",
  fileNote: "Para Apple Calendar, Outlook y otros calendarios.",
  almanac: (year: number) => `Descargar el almanaque ${year} (PDF)`,
  almanacNote: "El año completo para imprimir, calculado para Perú.",
  close: "Cerrar",
  closeLead:
    "Lleva las fechas de tu lista a Google Calendar, Apple u Outlook.",
  loading: "Descargando las posiciones de los planetas",
  computing: "Calculando el año",
  failed: "No se pudo cargar el calendario.",
  failedHint: "Revisa tu conexión y vuelve a intentarlo.",
  retry: "Volver a intentar",
  views: "Vista",
  globe: "Globo",
  system: "Sistema solar",
  calendar: "Año",
  overhead: "Sol en el cenit al mediodía",
  radiant: "Radiante",
  seen: (hours: string) => `Se ve ${hours}`,
  unseen: "No se ve",
  checking: "Calculando si se ve desde aquí",
  when: "Hora que muestra el dibujo",
  play: "Reproducir",
  pause: "Pausar",
  backToBest: "Volver a la mejor hora",
  drag: "Arrastra para girar. Toca un punto del mapa para ver el cielo desde ahí.",
  dragSystem:
    "Arrastra para girar y acerca con la rueda o con dos dedos. Las distancias están a escala; los tamaños y la distancia a la Luna, no.",
  globeLabel: (title: string, place: string) =>
    `Globo terrestre con ${place} y las zonas desde donde se ve: ${title}`,
  systemLabel: (title: string) =>
    `Posiciones de los planetas alrededor del Sol: ${title}`,
  legend: {
    none: "De día y de noche a esa hora",
    region: "Zona donde se ve a esa hora",
    solar: "Cuánto tapa la Luna al Sol; cada franja es un 20 % más",
    lunar: "Zona donde la Luna está sobre el horizonte a esa hora",
  },
  facts: {
    separation: "Separación",
    fromSun: "Separación del Sol",
    distance: "Distancia",
    rate: "Meteoros por hora, con cielo ideal",
    exact: "Momento exacto",
  },
  categories: {
    eclipses: "Eclipses",
    meteors: "Meteoros",
    moon: "Luna",
    encounters: "Encuentros",
    planets: "Planetas",
    sun: "Sol y estaciones",
  } satisfies Record<Category, string>,
  method: "Calculado con la efeméride DE440 del JPL, según el método de",
  eclipseCredit:
    "Eclipse Predictions by Fred Espenak (NASA's GSFC). Lluvias de meteoros: International Meteor Organization.",
  mapCredit: "Ciudades de GeoNames (CC BY 4.0). Mapa de Natural Earth.",
  source: "Código en GitHub",
};

const en: typeof es = {
  title: "Astronomical calendar",
  tagline: "The sky over your city, date by date.",
  nav: { explore: "Explore", dates: "All dates", questions: "Questions" },
  add: "Add to calendar",
  heroTitle: (place) =>
    place ? `The sky over ${place}, date by date.` : "Your sky, date by date.",
  heroSub: (year) =>
    `Eclipses, meteor showers, moons and planets in ${year}. Pick your city and see when to go out, and where to look.`,
  next: "Next",
  eventsTitle: (year) => `Everything in ${year}`,
  eventsLead: (place) =>
    `Tap a date to see it in the drawing. Times are local to ${place}.`,
  previousEvent: "Previous event",
  nextEvent: "Next event",
  questionsTitle: "Questions",
  questions: [
    [
      "How exact is it?",
      "Against the printed Calendario Astronómico 2026, seasons and Moon phases agree within a minute, and eclipse maxima within 3 seconds.",
    ],
    [
      "Where do the numbers come from?",
      "Positions come from DE440, the NASA JPL ephemeris. Your browser computes every date when you open the page. No server keeps a list.",
    ],
    [
      "Why do times change from city to city?",
      "An event happens at one instant, but each city has its own clock and horizon. The time you see is when to look from yours.",
    ],
    [
      "Can I put it in my calendar?",
      "Yes. Sign in with Google to add it straight to Google Calendar, or download an .ics file for Apple or Outlook. Either way you get the events your list is showing.",
    ],
  ],
  methodLink: "How it is computed",
  closeTitle: "Don't miss the next one.",
  otherLanguage: "Español",
  place: "Place",
  searchPlace: "Search for a city",
  noPlace: "No city has that name. Try a larger one nearby.",
  previousYear: "Previous year",
  nextYear: "Next year",
  year: "Year",
  filter: "What to show",
  onlySeen: (place) => `Only what ${place} can see`,
  noEvents: "No event matches what you chose.",
  showAll: "Show everything",
  count: (count) => (count === 1 ? "1 event" : `${count} events`),
  addSummary: (count, year, place) =>
    `${count === 1 ? "1 event" : `${count} events`} of ${year} for ${place}: the ones your list shows. Filter it to take fewer.`,
  toGoogle: "Add to Google Calendar",
  googleNote:
    "Creates a new calendar in your account, and lunario can only touch that one. Nothing passes through our servers.",
  privacy: "Privacy",
  waiting: "Waiting for Google…",
  addingEvents: (done, total) => `Adding ${done} of ${total}`,
  added: (count, name) =>
    `Done. The calendar “${name}” has ${count === 1 ? "1 event" : `${count} events`}.`,
  openGoogle: "Open Google Calendar",
  addFailed: {
    blocked:
      "The browser blocked Google's window. Allow pop-ups and try again.",
    denied:
      "Permission to create the calendar is missing. Try again and tick it in Google's window.",
    other: "It did not finish. Try again: events are not duplicated.",
  },
  file: "Download .ics file",
  fileNote: "For Apple Calendar, Outlook and other calendars.",
  almanac: (year) => `Download the ${year} almanac (PDF)`,
  almanacNote: "The whole year to print, in Spanish, computed for Peru.",
  close: "Close",
  closeLead: "Take the dates in your list to Google Calendar, Apple or Outlook.",
  loading: "Downloading the positions of the planets",
  computing: "Computing the year",
  failed: "The calendar did not load.",
  failedHint: "Check your connection and try again.",
  retry: "Try again",
  views: "View",
  globe: "Globe",
  system: "Solar system",
  calendar: "Year",
  overhead: "Sun overhead at noon",
  radiant: "Radiant",
  seen: (hours) => `Visible ${hours}`,
  unseen: "Not visible",
  checking: "Checking if it is visible from here",
  when: "Time in the drawing",
  play: "Play",
  pause: "Pause",
  backToBest: "Back to the best time",
  drag: "Drag to turn. Tap a point on the map to see the sky from there.",
  dragSystem:
    "Drag to turn, and zoom with the wheel or two fingers. Distances are to scale; sizes and the distance to the Moon are not.",
  globeLabel: (title, place) =>
    `A globe with ${place} and where this can be seen from: ${title}`,
  systemLabel: (title) => `The planets around the Sun: ${title}`,
  legend: {
    none: "Day and night at that time",
    region: "Where it can be seen at that time",
    solar: "How much of the Sun is covered; each band is 20% more",
    lunar: "Where the Moon is above the horizon at that time",
  },
  facts: {
    separation: "Separation",
    fromSun: "Separation from the Sun",
    distance: "Distance",
    rate: "Meteors an hour, in an ideal sky",
    exact: "Exact time",
  },
  categories: {
    eclipses: "Eclipses",
    meteors: "Meteors",
    moon: "Moon",
    encounters: "Encounters",
    planets: "Planets",
    sun: "Sun and seasons",
  },
  method: "Computed with the JPL ephemeris DE440, after the method of",
  eclipseCredit:
    "Eclipse Predictions by Fred Espenak (NASA's GSFC). Meteor showers: International Meteor Organization.",
  mapCredit: "Cities from GeoNames (CC BY 4.0). Map from Natural Earth.",
  source: "Code on GitHub",
};

export const text: Record<Lang, typeof es> = { es, en };

const directions: Record<Lang, string[]> = {
  es: [
    "norte",
    "noreste",
    "este",
    "sureste",
    "sur",
    "suroeste",
    "oeste",
    "noroeste",
  ],
  en: [
    "north",
    "northeast",
    "east",
    "southeast",
    "south",
    "southwest",
    "west",
    "northwest",
  ],
};

const LOW = 5;
const HIGH = 80;

function whereToLook(sighting: Sighting, lang: Lang): string {
  const { altitude, azimuth } = sighting;
  const height = Math.round(altitude);
  const direction = directions[lang][Math.round(azimuth / 45) % 8]!;
  if (lang === "es") {
    if (altitude > HIGH) return "casi sobre tu cabeza";
    return altitude < LOW
      ? `muy cerca del horizonte, hacia el ${direction}`
      : `a ${height}° de altura, hacia el ${direction}`;
  }
  if (altitude > HIGH) return "almost straight up";
  return altitude < LOW
    ? `close to the horizon in the ${direction}`
    : `${height}° high in the ${direction}`;
}

function covered(event: Event, sighting: Sighting, lang: Lang): string {
  const part = sighting.magnitude;
  if (part === null || part <= 0) return "";
  const share = percent(Math.min(part, 1), lang);
  if (event.kind === "solar_eclipse") {
    return lang === "es"
      ? ` La Luna tapa hasta el ${share} del diámetro del Sol. Nunca mires el Sol sin lentes para eclipses.`
      : ` The Moon covers up to ${share} of the Sun's diameter. Never look at the Sun without eclipse glasses.`;
  }
  return lang === "es"
    ? ` La sombra de la Tierra cubre hasta el ${share} del diámetro de la Luna.`
    : ` The Earth's shadow covers up to ${share} of the Moon's diameter.`;
}

/** The hours a place sees it, with the date when they start on another day. */
export function hours(
  event: Event,
  { start, end }: Sighting,
  place: Place,
  lang: Lang,
): string {
  const [from, to] = [start, end].map((instant) =>
    time(instant, lang, place.zone),
  );
  const date = sameDay(start, event.at, place.zone)
    ? undefined
    : shortDate(start, lang, place.zone);
  if (lang === "es") return `${date ? `el ${date} ` : ""}de ${from} a ${to}`;
  return `${date ? `on ${date} ` : ""}from ${from} to ${to}`;
}

/** When and where to look from a place. */
export function advice(
  event: Event,
  sighting: Sighting | null,
  place: Place,
  lang: Lang,
): string {
  const name = place.name[lang];
  if (event.kind === "overhead_sun") {
    return lang === "es"
      ? `Ese día, al mediodía solar, el Sol pasa por encima de ${name} y las cosas verticales no hacen sombra.`
      : `At solar noon that day the Sun passes straight over ${name}, and upright things cast no shadow.`;
  }
  if (isDateOnly(event)) {
    return lang === "es"
      ? "Es una fecha del calendario: no hay nada especial que ver en el cielo."
      : "This is a date in the calendar, with nothing special to see in the sky.";
  }
  if (!sighting) {
    return lang === "es" ? `No se ve desde ${name}.` : `Not visible from ${name}.`;
  }

  const when = hours(event, sighting, place, lang);
  const best = time(sighting.best, lang, place.zone);
  const where = whereToLook(sighting, lang);
  const more = covered(event, sighting, lang);
  return lang === "es"
    ? `Desde ${name} se ve ${when}. La mejor hora es ${/^0?1\D/.test(best) ? "a la" : "a las"} ${best}, ${where}.${more}`
    : `Visible from ${name} ${when}. The best time is ${best}, ${where}.${more}`;
}
