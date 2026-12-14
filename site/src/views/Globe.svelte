<script lang="ts">
  import {
    Group,
    Mesh,
    MeshBasicMaterial,
    Sphere,
    SphereGeometry,
    Vector3,
  } from "three";
  import { onMount } from "svelte";
  import { calendar } from "../calendar.svelte";
  import { Earth, fromGlobe, onGlobe, Shade } from "../earth";
  import type { Event } from "../events";
  import { isDateOnly } from "../events";
  import { skyAt, tokenOf, type Sky } from "../sky";
  import { line, Stage, tokenColor, type Label, type Token } from "../stage";
  import { objectNames } from "../text";

  const FIRST_HEIGHT = 1.1;
  const HEIGHT_STEP = 0.09;
  const PATH_HEIGHT = 1.003;

  let canvas: HTMLCanvasElement;
  let labels: HTMLElement;
  let stage = $state.raw<Stage>();
  let scheme = $state(0);

  const globe = new Sphere(new Vector3(), 1);
  const earth = new Earth();
  const marks = new Group();
  const path = new Group();
  const ball = new SphereGeometry(1, 24, 12);

  const shadeOf = (event: Event | undefined) => {
    if (!event || isDateOnly(event)) return Shade.Night;
    if (event.kind === "solar_eclipse") return Shade.SolarEclipse;
    return event.kind === "lunar_eclipse" ? Shade.Moon : Shade.Dark;
  };

  /** What the event is about, where it is overhead. */
  function bodiesOf(event: Event, sky: Sky) {
    if (event.radiant) {
      const [ascension, latitude] = event.radiant;
      return [
        {
          name: calendar.text.radiant,
          token: tokenOf("radiant"),
          longitude: ascension - sky.sidereal,
          latitude,
          distanceKm: Infinity,
        },
      ];
    }
    const names = event.kind === "earth_apsis" ? ["sun"] : event.objects;
    return names.flatMap((name) => {
      const object = sky.objects.get(name);
      return object
        ? [
            {
              ...object,
              name: objectNames[calendar.lang][name] ?? name,
              token: tokenOf(name),
            },
          ]
        : [];
    });
  }

  function clear(group: Group) {
    for (const child of [...group.children]) {
      group.remove(child);
      if (!(child instanceof Mesh)) continue;
      if (child.geometry !== ball) child.geometry.dispose();
      child.material.dispose();
    }
  }

  function dot(position: Vector3, token: Token, pixels: number): Mesh {
    const mesh = new Mesh(
      ball,
      new MeshBasicMaterial({ color: tokenColor(token) }),
    );
    mesh.position.copy(position);
    mesh.userData.pixels = pixels;
    return mesh;
  }

  onMount(() => {
    const made = new Stage(canvas, labels);
    made.occluder = globe;
    made.scene.add(earth, marks, path);
    made.fit(FIRST_HEIGHT + HEIGHT_STEP);
    made.onscheme(() => {
      earth.paint();
      scheme++;
    });
    made.onrender = () => {
      for (const child of marks.children) {
        const { pixels } = child.userData;
        if (pixels) {
          child.scale.setScalar(made.pixelAt(child.position) * pixels);
        }
      }
    };
    made.onclick((caster) => {
      const hit = caster.ray.intersectSphere(globe, new Vector3());
      if (!hit) return;
      const { longitude, latitude } = fromGlobe(hit);
      calendar.goNear(latitude, longitude);
    });
    earth.loadMap().then(
      () => made.invalidate(),
      (error: unknown) => console.error(error),
    );
    stage = made;
    return () => {
      made.dispose();
      earth.dispose();
      clear(marks);
      clear(path);
      ball.dispose();
    };
  });

  const sky = $derived(skyAt(calendar.time));

  $effect(() => {
    void scheme;
    const event = calendar.selected;
    const place = calendar.place;
    if (!stage || !place) return;

    const bodies = event ? bodiesOf(event, sky) : [];
    earth.show(
      shadeOf(event),
      sky.objects.get("sun")!,
      sky.objects.get("moon")!,
      bodies,
    );

    clear(marks);
    const here = onGlobe(place.longitude, place.latitude);
    const named: Label[] = [
      { text: place.name[calendar.lang], position: here },
    ];
    marks.add(dot(here, "--surface", 7), dot(here, "--accent", 5));
    bodies.forEach(({ name, token, longitude, latitude }, index) => {
      const below = onGlobe(longitude, latitude);
      const above = below
        .clone()
        .multiplyScalar(FIRST_HEIGHT + index * HEIGHT_STEP);
      marks.add(
        line([below, above], tokenColor(token), 1.5),
        dot(above, token, 7),
      );
      named.push({ text: name, position: above });
    });
    stage.setLabels(named);
  });

  $effect(() => {
    void scheme;
    const route = calendar.selected?.path;
    clear(path);
    if (!stage || !route) return;
    const raise = ([longitude, latitude]: [number, number]) =>
      onGlobe(longitude, latitude).multiplyScalar(PATH_HEIGHT);
    const color = tokenColor("--umbra");
    path.add(
      line(route.middle.map(raise), color, 2),
      ...route.edges
        .filter((edge) => edge.length > 1)
        .map((edge) => line(edge.map(raise), color, 1)),
    );
    stage.invalidate();
  });

  // The place when it sees the event, or the side of the Earth that does.
  const target = $derived.by(() => {
    const { selected, place } = calendar;
    if (!place) return undefined;
    const here = onGlobe(place.longitude, place.latitude);
    if (!selected || isDateOnly(selected) || calendar.sighting(selected)) {
      return here;
    }
    if (calendar.sighting(selected) === undefined) return undefined;
    const [body] = bodiesOf(selected, skyAt(selected.at));
    return body ? onGlobe(body.longitude, body.latitude) : here;
  });

  $effect(() => {
    if (target) stage?.flyTo(target);
  });
</script>

<div class="stage">
  <!-- A drawing to whoever cannot see it; the list and the slider say the rest. -->
  <!-- svelte-ignore a11y_no_interactive_element_to_noninteractive_role -->
  <canvas
    bind:this={canvas}
    role="img"
    aria-label={calendar.text.globeLabel(
      calendar.selected?.title[calendar.lang] ?? "",
      calendar.place?.name[calendar.lang] ?? "",
    )}
  ></canvas>
  <div class="labels" bind:this={labels} aria-hidden="true"></div>
</div>
