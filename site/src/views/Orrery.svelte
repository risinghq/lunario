<script lang="ts">
  import {
    AmbientLight,
    Group,
    Mesh,
    MeshBasicMaterial,
    MeshLambertMaterial,
    PointLight,
    SphereGeometry,
    Vector3,
  } from "three";
  import { onMount } from "svelte";
  import { calendar } from "../calendar.svelte";
  import { fromSun, orbit, PLANETS, skyAt, tokenOf } from "../sky";
  import { line, Stage, tokenColor, type Label } from "../stage";
  import { objectNames } from "../text";

  /** The obliquity of J2000. */
  const TILT = 23.4392911 * (Math.PI / 180);
  const RADIANS = Math.PI / 180;
  /** The Moon's distance as drawn, as a part of the view. */
  const MOON_REACH = 0.12;
  const VIEW_DIRECTION = new Vector3(0, -0.82, 1);
  const worlds = [...PLANETS, "earth"];

  const pixels: Record<string, number> = {
    sun: 13,
    mercury: 5,
    venus: 7,
    earth: 8,
    moon: 4,
    mars: 6,
    jupiter: 11,
    saturn: 10,
    uranus: 8,
    neptune: 8,
  };

  let canvas: HTMLCanvasElement;
  let labels: HTMLElement;
  let stage = $state.raw<Stage>();
  let scheme = $state(0);

  const orbits = new Group();
  const bodies = new Group();
  const ball = new SphereGeometry(1, 32, 16);

  function clear(group: Group) {
    for (const child of [...group.children]) {
      group.remove(child);
      if (!(child instanceof Mesh)) continue;
      if (child.geometry !== ball) child.geometry.dispose();
      child.material.dispose();
    }
  }

  onMount(() => {
    const made = new Stage(canvas, labels);
    const sunlight = new PointLight(0xffffff, 2.6, 0, 0);
    made.scene.add(orbits, bodies, sunlight, new AmbientLight(0xffffff, 1.5));
    made.fit(1.12);
    made.onscheme(() => scheme++);
    made.onrender = () => {
      for (const child of bodies.children) {
        const { pixels } = child.userData;
        if (pixels) {
          child.scale.setScalar(made.pixelAt(child.position) * pixels);
        }
      }
    };
    made.flyTo(VIEW_DIRECTION);
    stage = made;
    return () => {
      made.dispose();
      clear(orbits);
      clear(bodies);
      ball.dispose();
    };
  });

  const involved = $derived(new Set(calendar.selected?.objects ?? []));
  const at = $derived(calendar.selected?.at ?? calendar.time);

  /** Astronomical units from the centre to the edge of the drawing. */
  const reach = $derived.by(() => {
    const sky = skyAt(at);
    const far = PLANETS.filter((name) => involved.has(name)).map((name) =>
      fromSun(sky, name).length(),
    );
    return Math.max(1.05, ...far);
  });

  $effect(() => {
    void scheme;
    if (!stage) return;
    clear(orbits);
    for (const name of worlds) {
      const points = orbit(at, name).map((point) => point.divideScalar(reach));
      // The far planets would only be arcs outside the drawing.
      if (points[0]!.length() > 2.2) continue;
      const isInvolved = name === "earth" || involved.has(name);
      orbits.add(
        line(
          points,
          tokenColor(isInvolved ? tokenOf(name) : "--fg-subtle"),
          isInvolved ? 2 : 1,
          isInvolved ? 0.8 : 0.45,
        ),
      );
    }
    stage.invalidate();
  });

  $effect(() => {
    void scheme;
    if (!stage) return;
    const sky = skyAt(calendar.time);
    const names = objectNames[calendar.lang];
    const label: Label[] = [];
    clear(bodies);

    const place = (name: string, position: Vector3) => {
      const color = tokenColor(tokenOf(name));
      const mesh = new Mesh(
        ball,
        name === "sun"
          ? new MeshBasicMaterial({ color })
          : new MeshLambertMaterial({ color }),
      );
      mesh.position.copy(position);
      mesh.userData.pixels = pixels[name];
      bodies.add(mesh);
      return position;
    };

    const sun = place("sun", new Vector3());
    const earth = place("earth", fromSun(sky, "earth").divideScalar(reach));
    label.push(
      { text: names.sun!, position: sun },
      { text: names.earth!, position: earth },
    );
    const others: Label[] = [];
    for (const name of PLANETS) {
      const position = fromSun(sky, name).divideScalar(reach);
      if (position.length() > 1.4) continue;
      place(name, position);
      const isInvolved = involved.has(name);
      (isInvolved ? label : others).push({
        text: names[name]!,
        position,
        muted: !isInvolved,
      });
    }

    const look = (to: Vector3, name: string) =>
      bodies.add(line([earth, to], tokenColor(tokenOf(name)), 1.5, 0.9));
    const along = (direction: Vector3, length: number) =>
      earth.clone().addScaledVector(direction.clone().normalize(), length);

    if (involved.has("moon")) {
      const moon = along(sky.objects.get("moon")!.vector, MOON_REACH);
      place("moon", moon);
      look(moon, "moon");
      label.push({ text: names.moon!, position: moon });
    }
    for (const name of involved) {
      if (name === "moon" || name === "earth") continue;
      if (name === "sun") {
        look(sun, "sun");
      } else if (PLANETS.includes(name)) {
        look(fromSun(sky, name).divideScalar(reach), name);
      } else if (sky.objects.has(name)) {
        const end = along(sky.objects.get(name)!.vector, 0.6);
        look(end, name);
        label.push({ text: names[name] ?? name, position: end });
      }
    }
    const radiant = calendar.selected?.radiant;
    if (radiant) {
      const [ascension, declination] = radiant.map((angle) => angle * RADIANS);
      const direction = new Vector3(
        Math.cos(declination!) * Math.cos(ascension!),
        Math.cos(declination!) * Math.sin(ascension!),
        Math.sin(declination!),
      ).applyAxisAngle(new Vector3(1, 0, 0), -TILT);
      const end = along(direction, 0.6);
      look(end, "radiant");
      label.push({ text: calendar.text.radiant, position: end });
    }
    stage.setLabels([...label, ...others]);
  });
</script>

<div class="stage">
  <!-- A drawing to whoever cannot see it; the list and the slider say the rest. -->
  <!-- svelte-ignore a11y_no_interactive_element_to_noninteractive_role -->
  <canvas
    bind:this={canvas}
    role="img"
    aria-label={calendar.text.systemLabel(
      calendar.selected?.title[calendar.lang] ?? "",
    )}
  ></canvas>
  <div class="labels" bind:this={labels} aria-hidden="true"></div>
</div>
