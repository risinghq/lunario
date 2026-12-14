// A three.js drawing with labels, drawn again only when something changes.

import {
  Color,
  ColorManagement,
  LinearSRGBColorSpace,
  PerspectiveCamera,
  Raycaster,
  Scene,
  Sphere,
  Spherical,
  Vector2,
  Vector3,
  WebGLRenderer,
} from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { Line2 } from "three/addons/lines/Line2.js";
import { LineGeometry } from "three/addons/lines/LineGeometry.js";
import { LineMaterial } from "three/addons/lines/LineMaterial.js";

// The tokens reach the screen as they are written.
ColorManagement.enabled = false;

const FIELD_OF_VIEW = 30;
const FLIGHT_MS = 600;
const LABEL_GAP = 12;
const CLICK_PIXELS = 4;

const stillness = matchMedia("(prefers-reduced-motion: reduce)");
const darkness = matchMedia("(prefers-color-scheme: dark)");

/**
 * A custom property. The theme drops the ones whose full name is nowhere in the
 * CSS or the script, so a name is never put together from parts.
 */
export type Token = `--${string}`;

export interface Label {
  text: string;
  /** Moves with the object when it is the object's own vector. */
  position: Vector3;
  muted?: boolean;
}

const swatch = document
  .createElement("canvas")
  .getContext("2d", { willReadFrequently: true })!;

/** The colour a token has in the current scheme. */
export function tokenColor(token: Token): Color {
  const probe = document.createElement("span");
  probe.style.color = `var(${token})`;
  document.body.append(probe);
  swatch.fillStyle = getComputedStyle(probe).color;
  probe.remove();
  swatch.fillRect(0, 0, 1, 1);
  const [red, green, blue] = swatch.getImageData(0, 0, 1, 1).data;
  return new Color(red! / 255, green! / 255, blue! / 255);
}

/** A line with a width in pixels. */
export function line(
  points: Vector3[],
  color: Color,
  width = 1.5,
  opacity = 1,
): Line2 {
  const geometry = new LineGeometry();
  geometry.setPositions(points.flatMap((point) => point.toArray()));
  const material = new LineMaterial({
    color,
    linewidth: width,
    opacity,
    transparent: opacity < 1,
  });
  return new Line2(geometry, material);
}

export class Stage {
  readonly scene = new Scene();
  readonly camera = new PerspectiveCamera(FIELD_OF_VIEW, 1, 0.1, 100);
  readonly #renderer: WebGLRenderer;
  readonly #controls: OrbitControls;
  readonly #canvas: HTMLCanvasElement;
  readonly #host: HTMLElement;
  readonly #resizes: ResizeObserver;
  readonly #stop = new AbortController();

  /** What has to fit in the view around the origin. */
  #radius = 1;
  #fitted = 0;
  #frame = 0;
  #flight = 0;
  #labels: { label: Label; element: HTMLElement; size: Vector2 }[] = [];

  /** Hides the labels behind it. */
  occluder: Sphere | undefined;
  onrender: (() => void) | undefined;

  constructor(canvas: HTMLCanvasElement, labels: HTMLElement) {
    this.#canvas = canvas;
    this.#host = labels;
    this.#renderer = new WebGLRenderer({
      canvas,
      antialias: true,
      alpha: true,
    });
    this.#renderer.outputColorSpace = LinearSRGBColorSpace;
    this.camera.up.set(0, 0, 1);
    this.camera.position.set(1, 0, 0);

    this.#controls = new OrbitControls(this.camera, canvas);
    this.#controls.enablePan = false;
    this.#controls.addEventListener("change", () => this.invalidate());
    this.#controls.addEventListener("start", () =>
      cancelAnimationFrame(this.#flight),
    );
    // A vertical swipe scrolls the page.
    canvas.style.touchAction = "pan-y";

    this.#resizes = new ResizeObserver(() => this.#resize());
    this.#resizes.observe(canvas.parentElement!);
    this.#resize();
  }

  get height(): number {
    return this.#canvas.clientHeight;
  }

  /** World units a pixel covers at a point. */
  pixelAt(point: Vector3): number {
    const distance = this.camera.position.distanceTo(point);
    const half = Math.tan((FIELD_OF_VIEW / 2) * (Math.PI / 180));
    return (2 * distance * half) / this.height;
  }

  /** Calls back now and each time the colours of the page change. */
  onscheme(paint: () => void) {
    darkness.addEventListener(
      "change",
      () => {
        paint();
        this.invalidate();
      },
      { signal: this.#stop.signal },
    );
    paint();
  }

  /** Calls back with the ray under a click that did not drag. */
  onclick(pick: (caster: Raycaster) => void) {
    const { signal } = this.#stop;
    const down = new Vector2();
    this.#canvas.addEventListener(
      "pointerdown",
      (event) => down.set(event.clientX, event.clientY),
      { signal },
    );
    this.#canvas.addEventListener(
      "click",
      (event) => {
        const moved = down.distanceTo(new Vector2(event.clientX, event.clientY));
        if (moved > CLICK_PIXELS) return;
        const box = this.#canvas.getBoundingClientRect();
        const caster = new Raycaster();
        caster.setFromCamera(
          new Vector2(
            ((event.clientX - box.left) / box.width) * 2 - 1,
            1 - ((event.clientY - box.top) / box.height) * 2,
          ),
          this.camera,
        );
        pick(caster);
      },
      { signal },
    );
  }

  fit(radius: number) {
    this.#radius = radius;
    this.#resize();
  }

  /** Turns the camera until it looks at the origin from a direction. */
  flyTo(direction: Vector3) {
    cancelAnimationFrame(this.#flight);
    // Spherical has its pole on y.
    const upright = (vector: Vector3) =>
      new Spherical().setFromVector3(
        new Vector3(vector.y, vector.z, vector.x),
      );
    const from = upright(this.camera.position);
    const to = upright(direction);
    const turn =
      ((((to.theta - from.theta + Math.PI) % (2 * Math.PI)) + 2 * Math.PI) %
        (2 * Math.PI)) -
      Math.PI;

    const place = (part: number) => {
      const at = new Vector3().setFromSpherical(
        new Spherical(
          from.radius,
          from.phi + (to.phi - from.phi) * part,
          from.theta + turn * part,
        ).makeSafe(),
      );
      this.camera.position.set(at.z, at.x, at.y);
      this.#controls.update();
      this.invalidate();
    };
    if (stillness.matches) return place(1);

    const began = performance.now();
    const step = (now: number) => {
      const part = Math.min(1, Math.max(0, now - began) / FLIGHT_MS);
      place(1 - (1 - part) ** 3);
      if (part < 1) this.#flight = requestAnimationFrame(step);
    };
    this.#flight = requestAnimationFrame(step);
  }

  /** The first labels keep their place when two would touch. */
  setLabels(labels: Label[]) {
    const same =
      labels.length === this.#labels.length &&
      labels.every((label, index) => {
        const old = this.#labels[index]!.label;
        return old.text === label.text && old.muted === label.muted;
      });
    if (same) {
      labels.forEach((label, index) => (this.#labels[index]!.label = label));
    } else {
      const elements = labels.map((label) => {
        const element = document.createElement("span");
        element.textContent = label.text;
        element.toggleAttribute("data-muted", label.muted ?? false);
        return element;
      });
      this.#host.replaceChildren(...elements);
      this.#labels = labels.map((label, index) => {
        const element = elements[index]!;
        const size = new Vector2(element.offsetWidth, element.offsetHeight);
        return { label, element, size };
      });
    }
    this.invalidate();
  }

  invalidate() {
    if (this.#frame) return;
    this.#frame = requestAnimationFrame(() => {
      this.#frame = 0;
      this.onrender?.();
      this.#renderer.render(this.scene, this.camera);
      this.#placeLabels();
    });
  }

  dispose() {
    cancelAnimationFrame(this.#frame);
    cancelAnimationFrame(this.#flight);
    this.#stop.abort();
    this.#resizes.disconnect();
    this.#controls.dispose();
    this.#renderer.dispose();
  }

  #resize() {
    const { clientWidth: width, clientHeight: height } =
      this.#canvas.parentElement!;
    if (!width || !height) return;
    this.#renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
    this.#renderer.setSize(width, height);
    this.camera.aspect = width / height;
    this.camera.updateProjectionMatrix();

    const half = (FIELD_OF_VIEW / 2) * (Math.PI / 180);
    const across = Math.atan(Math.tan(half) * Math.min(1, width / height));
    const distance = this.#radius / Math.sin(across);
    const zoom = this.#fitted ? this.camera.position.length() / this.#fitted : 1;
    this.#fitted = distance;
    this.#controls.minDistance = Math.max(distance * 0.4, 1.3);
    this.#controls.maxDistance = distance * 1.4;
    this.camera.far = distance * 4;
    this.camera.position.setLength(distance * zoom);
    this.#controls.update();
    this.invalidate();
  }

  #isHidden(point: Vector3): boolean {
    if (!this.occluder) return false;
    const toPoint = point.clone().sub(this.camera.position);
    const distance = toPoint.length();
    const caster = new Raycaster(this.camera.position, toPoint.normalize());
    const hit = caster.ray.intersectSphere(this.occluder, new Vector3());
    return hit !== null && hit.distanceTo(this.camera.position) < distance - 0.02;
  }

  #placeLabels() {
    const { clientWidth: width, clientHeight: height } = this.#canvas;
    const spots = this.#labels.map(({ label }) => {
      const point = label.position.clone().project(this.camera);
      return {
        x: ((point.x + 1) / 2) * width,
        y: ((1 - point.y) / 2) * height,
        isShown: point.z < 1 && !this.#isHidden(label.position),
      };
    });
    const taken: [number, number, number, number][] = [];

    this.#labels.forEach(({ element, size }, index) => {
      const { x, y, isShown } = spots[index]!;
      const top = y - size.y / 2;
      const bottom = top + size.y;
      const fits = (left: number) =>
        left >= 0 &&
        left + size.x <= width &&
        top >= 0 &&
        bottom <= height &&
        !taken.some(
          ([l, t, r, b]) =>
            left < r && left + size.x > l && top < b && bottom > t,
        );
      const covers = (left: number) =>
        spots.some(
          (spot, other) =>
            other !== index &&
            spot.isShown &&
            spot.x > left &&
            spot.x < left + size.x &&
            spot.y > top &&
            spot.y < bottom,
        );
      const sides = [x + LABEL_GAP, x - LABEL_GAP - size.x].filter(fits);
      const left = sides.find((side) => !covers(side)) ?? sides[0];

      const shows = isShown && left !== undefined;
      element.style.visibility = shows ? "visible" : "hidden";
      if (!shows) return;
      element.style.translate = `${left}px ${top}px`;
      taken.push([left, top, left + size.x, bottom]);
    });
  }
}
