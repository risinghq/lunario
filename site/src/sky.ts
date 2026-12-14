// Where the objects are at an instant.

import { Vector3 } from "three";
import type { Token } from "./stage";
import init, { objects, sky, topics } from "./wasm/lunario.js";
import wasm from "./wasm/lunario_bg.wasm?url";

const DAY_MS = 86_400_000;
/** The Sun's pull, in cubic astronomical units per square day. */
const SUN_GM = 2.9591220828559e-4;
export const EARTH_RADIUS_KM = 6378.137;

export const PLANETS = [
  "mercury",
  "venus",
  "mars",
  "jupiter",
  "saturn",
  "uranus",
  "neptune",
];

const tokens: Record<string, Token> = {
  sun: "--sun",
  moon: "--moon",
  earth: "--earth",
  mercury: "--mercury",
  venus: "--venus",
  mars: "--mars",
  jupiter: "--jupiter",
  saturn: "--saturn",
  uranus: "--uranus",
  neptune: "--neptune",
};

/** The stars share one. */
export const tokenOf = (name: string): Token => tokens[name] ?? "--star";

export interface SkyObject {
  /** The place with it overhead, in degrees. */
  longitude: number;
  latitude: number;
  /** Infinity for a star. */
  distanceKm: number;
  /** From the Earth, in astronomical units on the ecliptic of J2000. */
  vector: Vector3;
}

export interface Sky {
  /** Greenwich sidereal time in degrees. */
  sidereal: number;
  objects: Map<string, SkyObject>;
}

let names: string[] = [];
/** The topics a reader can subscribe to, once `load` is done. */
export let offered: { slug: string; highlighted: boolean }[] = [];

/** Downloads the calculations and gives the module for the worker to share. */
export async function load(
  onprogress: (part: number) => void,
): Promise<WebAssembly.Module> {
  const response = await fetch(wasm);
  if (!response.ok || !response.body) {
    throw new Error(`${response.status} ${response.statusText}`);
  }
  let bytes = 0;
  const counted = response.body.pipeThrough(
    new TransformStream<Uint8Array<ArrayBuffer>, Uint8Array<ArrayBuffer>>({
      transform(chunk, controller) {
        bytes += chunk.byteLength;
        onprogress(Math.min(1, bytes / WASM_BYTES));
        controller.enqueue(chunk);
      },
    }),
  );
  const module = await WebAssembly.compileStreaming(
    new Response(counted, { headers: { "content-type": "application/wasm" } }),
  );
  await init({ module_or_path: module });
  names = objects();
  offered = JSON.parse(topics()) as typeof offered;
  return module;
}

export function skyAt(instant: number): Sky {
  const values = sky(instant);
  return {
    sidereal: values[0]!,
    objects: new Map(
      names.map((name, index) => {
        const [longitude, latitude, distanceKm, x, y, z] = values.subarray(
          1 + index * 6,
        );
        const vector = new Vector3(x, y, z);
        return [
          name,
          {
            longitude: longitude!,
            latitude: latitude!,
            distanceKm: distanceKm!,
            vector,
          },
        ];
      }),
    ),
  };
}

/** Where a planet, or the Earth, is from the Sun. */
export function fromSun(sky: Sky, name: string): Vector3 {
  const sun = sky.objects.get("sun")!.vector;
  return name === "earth"
    ? sun.clone().negate()
    : sky.objects.get(name)!.vector.clone().sub(sun);
}

/** The ellipse a planet, or the Earth, follows at an instant. */
export function orbit(instant: number, name: string, points = 256): Vector3[] {
  const position = fromSun(skyAt(instant), name);
  const velocity = fromSun(skyAt(instant + DAY_MS / 2), name).sub(
    fromSun(skyAt(instant - DAY_MS / 2), name),
  );
  const distance = position.length();
  const speed2 = velocity.lengthSq();
  const size = 1 / (2 / distance - speed2 / SUN_GM);

  const shape = position
    .clone()
    .multiplyScalar(speed2 - SUN_GM / distance)
    .addScaledVector(velocity, -position.dot(velocity))
    .divideScalar(SUN_GM);
  const eccentricity = shape.length();
  const along = shape.normalize();
  const across = position.clone().cross(velocity).cross(along).normalize();
  const width = size * Math.sqrt(1 - eccentricity ** 2);

  return Array.from({ length: points + 1 }, (_, index) => {
    const angle = (index / points) * 2 * Math.PI;
    return along
      .clone()
      .multiplyScalar(size * (Math.cos(angle) - eccentricity))
      .addScaledVector(across, width * Math.sin(angle));
  });
}

/** How far the Moon is ahead of the Sun, in degrees from 0 at the new moon. */
export function moonAge(instant: number): number {
  const { objects } = skyAt(instant);
  const longitude = (name: string) => {
    const { x, y } = objects.get(name)!.vector;
    return Math.atan2(y, x);
  };
  const ahead = ((longitude("moon") - longitude("sun")) * 180) / Math.PI;
  return (ahead + 360) % 360;
}
