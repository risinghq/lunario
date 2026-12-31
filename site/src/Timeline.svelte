<script lang="ts">
  import { Button } from "@risinghq/ui/svelte/button";
  import { calendar } from "./calendar.svelte";
  import { shortDate, time } from "./format";

  const MINUTE = 60_000;
  const PLAY_MS = 8000;

  let frame = $state(0);

  const zone = $derived(calendar.place?.zone ?? "UTC");
  const [start, end] = $derived(calendar.window);
  const sighting = $derived(
    calendar.selected && calendar.sighting(calendar.selected),
  );
  const part = (instant: number) => (instant - start) / (end - start);
  const spoken = (instant: number) =>
    `${shortDate(instant, calendar.lang, zone)}, ${time(instant, calendar.lang, zone)}`;

  function pause() {
    cancelAnimationFrame(frame);
    frame = 0;
  }

  function play() {
    const from = end - calendar.time < MINUTE ? start : calendar.time;
    const began = performance.now();
    const step = (now: number) => {
      const passed = (Math.max(0, now - began) / PLAY_MS) * (end - start);
      calendar.moveTo(Math.min(end, from + passed));
      frame = from + passed < end ? requestAnimationFrame(step) : 0;
    };
    frame = requestAnimationFrame(step);
  }

  $effect(() => {
    void calendar.selected;
    void calendar.place;
    return () => cancelAnimationFrame(frame);
  });
</script>

<div class="timeline">
  <Button
    aria-label={frame ? calendar.text.pause : calendar.text.play}
    onclick={frame ? pause : play}
  >
    <svg viewBox="0 0 16 16" aria-hidden="true">
      <path
        class="solid"
        d={frame ? "M4 3h3v10H4zM9 3h3v10H9z" : "M5 2.5v11l8-5.5z"}
      />
    </svg>
  </Button>
  <div class="track">
    {#if sighting}
      <i
        style:--from={part(sighting.start)}
        style:--to={part(sighting.end)}
      ></i>
    {/if}
    <label class="sr-only" for="when">{calendar.text.when}</label>
    <input
      id="when"
      type="range"
      aria-valuetext={spoken(calendar.time)}
      min={start}
      max={end}
      step={MINUTE}
      value={calendar.time}
      oninput={(event) => {
        pause();
        calendar.moveTo(Number(event.currentTarget.value));
      }}
    />
  </div>
  <output>{spoken(calendar.time)}</output>
  <Button
    variant="ghost"
    disabled={!calendar.isMoved}
    onclick={() => {
      pause();
      calendar.moveTo(undefined);
    }}>{calendar.text.backToBest}</Button
  >
</div>
