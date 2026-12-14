// The Earth with its map, its night and the places that see an event.

import { feature, mesh } from "topojson-client";
import type { GeometryCollection, Topology } from "topojson-specification";
import type { Position } from "geojson";
import atlas from "world-atlas/countries-50m.json?url";
import {
  CanvasTexture,
  Color,
  LinearMipmapLinearFilter,
  Mesh,
  ShaderMaterial,
  SphereGeometry,
  Vector3,
  Vector4,
} from "three";
import { EARTH_RADIUS_KM, type SkyObject } from "./sky";
import { tokenColor } from "./stage";

const MAP_WIDTH = 4096;
const MAP_HEIGHT = MAP_WIDTH / 2;
const MAX_BODIES = 3;
const RADIANS = Math.PI / 180;

/** What the colours of the map say. */
export enum Shade {
  Night,
  /** The sky is dark and every body is up. */
  Dark,
  SolarEclipse,
  /** The Moon is up. */
  Moon,
}

const vertexShader = /* glsl */ `
  varying vec3 normalAt;
  varying vec2 mapAt;
  varying float facing;

  void main() {
    normalAt = position;
    mapAt = uv;
    vec4 seen = modelViewMatrix * vec4(position, 1.0);
    facing = dot(normalize(normalMatrix * position), normalize(-seen.xyz));
    gl_Position = projectionMatrix * seen;
  }
`;

const fragmentShader = /* glsl */ `
  #define RADIANS 0.017453292519943295
  // WGS 84, and the radii of the Sun and the Moon in Earth radii.
  #define FLATNESS 0.00669437999014
  #define SUN_RADIUS 109.076
  #define MOON_RADIUS 0.2725

  uniform sampler2D map;
  uniform int shade;
  uniform int count;
  // A direction, and one over the distance in Earth radii.
  uniform vec4 bodies[${MAX_BODIES}];
  uniform vec4 sun;
  uniform vec4 moon;
  uniform vec3 ocean, land, border, night, seen, umbra;

  varying vec3 normalAt;
  varying vec2 mapAt;
  varying float facing;

  vec3 up, ground;

  vec3 toward(vec4 body) {
    return normalize(body.xyz - ground * body.w);
  }

  float altitude(vec4 body) {
    return asin(clamp(dot(up, toward(body)), -1.0, 1.0)) / RADIANS;
  }

  // Ink on the meridians and parallels, every 30 degrees.
  float graticule() {
    vec2 degrees = mapAt * vec2(360.0, 180.0);
    vec2 away = abs(fract(degrees / 30.0 + 0.5) - 0.5) * 30.0;
    vec2 line = 1.0 - smoothstep(vec2(0.0), 1.2 * fwidth(degrees), away);
    // Meridians crowd into a blot at the poles.
    return max(line.x * step(abs(degrees.y - 90.0), 75.0), line.y);
  }

  // Tints where a margin is positive and draws its edge.
  vec3 tint(vec3 color, float margin) {
    float width = fwidth(margin);
    float inside = smoothstep(-width, width, margin);
    float edge = 1.0 - smoothstep(width, 2.0 * width, abs(margin));
    float hatch = step(fract((gl_FragCoord.x + gl_FragCoord.y) / 8.0), 0.25);
    return mix(mix(color, seen, inside * (0.1 + 0.55 * hatch)), seen, edge);
  }

  vec3 eclipse(vec3 color) {
    vec3 s = toward(sun);
    vec3 m = toward(moon);
    float sunRadius = asin(SUN_RADIUS * sun.w);
    float moonRadius = asin(MOON_RADIUS / length(moon.xyz / moon.w - ground));
    float apart = atan(length(cross(s, m)), dot(s, m));
    float covered = (sunRadius + moonRadius - apart) / (2.0 * sunRadius);
    float width = fwidth(covered);
    float day = smoothstep(-0.5, 0.5, altitude(sun));
    if (covered <= 0.0) {
      return color;
    }

    float bands = covered * 5.0;
    float bandWidth = fwidth(bands);
    float near = abs(fract(bands + 0.5) - 0.5);
    float edge = 1.0 - smoothstep(bandWidth, 2.0 * bandWidth, near);
    float depth = 0.14 + 0.14 * min(floor(bands), 4.0);
    vec3 shaded = mix(mix(color, seen, depth), seen, 0.8 * edge);
    float total = smoothstep(width, -width, apart - abs(moonRadius - sunRadius));
    return mix(color, mix(shaded, umbra, total), day);
  }

  void main() {
    up = normalize(normalAt);
    float curve = 1.0 / sqrt(1.0 - FLATNESS * up.z * up.z);
    ground = up * curve * vec3(1.0, 1.0, 1.0 - FLATNESS);

    vec3 drawn = texture2D(map, mapAt).rgb;
    float ink = max(max(drawn.b * 0.75, drawn.g * 0.3), graticule() * 0.2);
    vec3 color = mix(mix(ocean, land, drawn.r), border, ink);
    float day = smoothstep(-6.0, 0.0, altitude(sun));
    color = mix(mix(color, night, 0.62), color, day);

    if (shade == ${Shade.Dark}) {
      float margin = -6.0 - altitude(sun);
      for (int i = 0; i < count; i++) {
        margin = min(margin, altitude(bodies[i]) - 5.0);
      }
      color = tint(color, margin);
    } else if (shade == ${Shade.Moon}) {
      color = tint(color, altitude(moon));
    } else if (shade == ${Shade.SolarEclipse}) {
      color = eclipse(color);
    }

    color = mix(border, color, smoothstep(0.0, 0.14, facing));
    gl_FragColor = vec4(color, 1.0);
  }
`;

/** Where a place is on a globe of radius 1. */
export function onGlobe(longitude: number, latitude: number): Vector3 {
  const around = longitude * RADIANS;
  const up = latitude * RADIANS;
  return new Vector3(
    Math.cos(up) * Math.cos(around),
    Math.cos(up) * Math.sin(around),
    Math.sin(up),
  );
}

export const fromGlobe = ({ x, y, z }: Vector3) => ({
  longitude: Math.atan2(y, x) / RADIANS,
  latitude: Math.asin(Math.min(1, Math.max(-1, z))) / RADIANS,
});

type Overhead = Pick<SkyObject, "longitude" | "latitude" | "distanceKm">;

const toBody = ({ longitude, latitude, distanceKm }: Overhead) => {
  const { x, y, z } = onGlobe(longitude, latitude);
  return new Vector4(x, y, z, EARTH_RADIUS_KM / distanceKm);
};

/** The land in red, the borders in green and the coasts in blue. */
async function drawMap(): Promise<HTMLCanvasElement> {
  const response = await fetch(atlas);
  if (!response.ok) throw new Error(`${response.status} ${atlas}`);
  const world = (await response.json()) as Topology<{
    land: GeometryCollection;
    countries: GeometryCollection;
  }>;

  const canvas = document.createElement("canvas");
  canvas.width = MAP_WIDTH;
  canvas.height = MAP_HEIGHT;
  const pen = canvas.getContext("2d")!;
  pen.fillStyle = "black";
  pen.fillRect(0, 0, MAP_WIDTH, MAP_HEIGHT);
  pen.globalCompositeOperation = "lighter";

  const trace = (points: Position[]) =>
    points.forEach(([longitude, latitude], index) => {
      const x = ((longitude! + 180) / 360) * MAP_WIDTH;
      const y = ((90 - latitude!) / 180) * MAP_HEIGHT;
      if (index) pen.lineTo(x, y);
      else pen.moveTo(x, y);
    });

  pen.beginPath();
  for (const { geometry } of feature(world, world.objects.land).features) {
    if (geometry.type === "MultiPolygon") {
      geometry.coordinates.flat().forEach(trace);
    } else if (geometry.type === "Polygon") {
      geometry.coordinates.forEach(trace);
    }
  }
  pen.fillStyle = "rgb(255 0 0)";
  pen.fill("evenodd");
  pen.strokeStyle = "rgb(0 0 255)";
  pen.lineWidth = 3;
  pen.stroke();

  pen.beginPath();
  const borders = mesh(world, world.objects.countries, (a, b) => a !== b);
  borders.coordinates.forEach(trace);
  pen.strokeStyle = "rgb(0 255 0)";
  pen.lineWidth = 2;
  pen.stroke();
  return canvas;
}

export class Earth extends Mesh<SphereGeometry, ShaderMaterial> {
  constructor() {
    const uniforms = {
      map: { value: new CanvasTexture(document.createElement("canvas")) },
      shade: { value: Shade.Night },
      count: { value: 0 },
      bodies: {
        value: Array.from({ length: MAX_BODIES }, () => new Vector4(1, 0, 0, 0)),
      },
      sun: { value: new Vector4(1, 0, 0, 0) },
      moon: { value: new Vector4(1, 0, 0, 1 / 60) },
      ocean: { value: new Color() },
      land: { value: new Color() },
      border: { value: new Color() },
      night: { value: new Color() },
      seen: { value: new Color() },
      umbra: { value: new Color() },
    };
    super(
      new SphereGeometry(1, 192, 96).rotateX(Math.PI / 2),
      new ShaderMaterial({ uniforms, vertexShader, fragmentShader }),
    );
  }

  async loadMap() {
    const texture = new CanvasTexture(await drawMap());
    texture.minFilter = LinearMipmapLinearFilter;
    texture.anisotropy = 8;
    this.material.uniforms.map!.value.dispose();
    this.material.uniforms.map!.value = texture;
  }

  paint() {
    const { uniforms } = this.material;
    uniforms.ocean!.value = tokenColor("--ocean");
    uniforms.land!.value = tokenColor("--land");
    uniforms.border!.value = tokenColor("--map-line");
    uniforms.night!.value = tokenColor("--night");
    uniforms.seen!.value = tokenColor("--seen");
    uniforms.umbra!.value = tokenColor("--umbra");
  }

  show(shade: Shade, sun: Overhead, moon: Overhead, bodies: Overhead[]) {
    const { uniforms } = this.material;
    uniforms.shade!.value = shade;
    uniforms.sun!.value = toBody(sun);
    uniforms.moon!.value = toBody(moon);
    const shown = bodies.slice(0, MAX_BODIES);
    uniforms.count!.value = shown.length;
    shown.forEach((body, index) => {
      uniforms.bodies!.value[index] = toBody(body);
    });
  }

  dispose() {
    this.geometry.dispose();
    this.material.uniforms.map!.value.dispose();
    this.material.dispose();
  }
}
