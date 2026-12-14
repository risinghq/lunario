<!-- One event of a list. It opens in the explorer. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import { calendar } from "./calendar.svelte";
  import type { Event } from "./events";
  import { dayIn, time, weekday } from "./format";
  import Glyph from "./Glyph.svelte";
  import { hours } from "./text";

  const { event }: { event: Event } = $props();

  const zone = $derived(calendar.place?.zone ?? "UTC");

  const seen = $derived.by(() => {
    const { place, lang, text } = calendar;
    const sighting = calendar.sighting(event);
    // The line is there before the answer, so the list does not jump.
    if (sighting === undefined || !place) return " ";
    if (sighting === null) return text.unseen;
    return text.seen(hours(event, sighting, place, lang));
  });

  function open() {
    calendar.select(event);
    // Also on the first page: it scrolls up to the drawing.
    void goto(calendar.href("/"));
  }
</script>

<button
  id={event.id}
  class="row"
  aria-current={event === calendar.selected || undefined}
  onclick={open}
>
  <span class="row-day">
    <b>{dayIn(event.at, zone).day}</b>
    <span>{weekday(event.at, calendar.lang, zone)}</span>
  </span>
  <span class="row-title">
    {event.title[calendar.lang]}
    {#if !event.dateOnly}<small>{seen}</small>{/if}
  </span>
  <span class="row-time">
    {time(event.at, calendar.lang, zone)}
    <Glyph category={event.category} />
  </span>
</button>
