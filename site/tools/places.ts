// Writes public/places.txt from two GeoNames files, unpacked in one folder:
// https://download.geonames.org/export/dump/cities15000.zip
// https://download.geonames.org/export/dump/alternateNamesV2.zip
//
//   bun run places FOLDER
//
// One city a line, the largest first: name, name in Spanish when it differs,
// country code, latitude, longitude and time zone. Tabs separate them, but the
// file ends in .txt because Cloudflare does not compress .tsv.

import { createReadStream } from "node:fs";
import { createInterface } from "node:readline";
import { join } from "node:path";

const SMALLEST = 50_000;
// Capitals of countries and of their regions count at any size.
const CAPITALS = new Set(["PPLC", "PPLA"]);
// A district of a city that is already in the list.
const DISTRICT = "PPLX";

const folder = process.argv[2];
if (!folder) throw new Error("usage: bun run places FOLDER");

const rows = (file: string) =>
  createInterface({ input: createReadStream(join(folder, file)) });

const cities: {
  id: string;
  name: string;
  code: string;
  latitude: number;
  longitude: number;
  zone: string;
  people: number;
}[] = [];

for await (const row of rows("cities15000.txt")) {
  const cell = row.split("\t");
  const people = Number(cell[14]);
  const kind = cell[7]!;
  if (kind === DISTRICT || (people < SMALLEST && !CAPITALS.has(kind))) continue;
  cities.push({
    id: cell[0]!,
    name: cell[1]!,
    latitude: Number(cell[4]),
    longitude: Number(cell[5]),
    code: cell[8]!,
    zone: cell[17]!,
    people,
  });
}

const names = new Map(cities.map((city) => [city.id, city.name]));
const spanish = new Map<string, { name: string; rank: number }>();

for await (const row of rows("alternateNamesV2.txt")) {
  const [, id, language, name, preferred, , colloquial, historic] =
    row.split("\t");
  const main = names.get(id!);
  if (language !== "es" || !main || colloquial || historic) continue;
  // "Ciudad de Salta" is a longer way to write Salta, not another name for it.
  const same = !preferred && name!.includes(main);
  const rank = preferred ? 2 : same ? 1 : 0;
  if (rank > (spanish.get(id!)?.rank ?? -1)) {
    spanish.set(id!, { name: same ? main : name!, rank });
  }
}

cities.sort((a, b) => b.people - a.people);

const lines = cities.map((city) => {
  const name = spanish.get(city.id)?.name ?? "";
  return [
    city.name,
    name === city.name ? "" : name,
    city.code,
    city.latitude.toFixed(2),
    city.longitude.toFixed(2),
    city.zone,
  ].join("\t");
});

await Bun.write("public/places.txt", lines.join("\n") + "\n");
console.log(`${lines.length} places`);
