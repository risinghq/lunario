<script lang="ts">
  import { calendar } from "./calendar.svelte";
  import { categoryOf, isDateOnly } from "./events";
  import { angle, longDate, number, offset, time } from "./format";
  import Glyph from "./Glyph.svelte";
  import { advice } from "./text";

  const { text, lang } = $derived(calendar);
  const event = $derived(calendar.place ? calendar.selected : undefined);
  const zone = $derived(calendar.place?.zone ?? "UTC");
  const sighting = $derived(event && calendar.sighting(event));
  const isWaiting = $derived(
    !!event && sighting === undefined && !isDateOnly(event),
  );

  const facts = $derived.by(() => {
    if (!event) return [];
    const found: [string, string][] = [
      [
        text.facts.exact,
        `${time(event.at, lang, zone)} (${offset(event.at, lang, zone)})`,
      ],
    ];
    if (event.separation !== undefined) {
      const name =
        event.kind === "greatest_elongation"
          ? text.facts.fromSun
          : text.facts.separation;
      found.push([name, angle(event.separation, lang)]);
    }
    if (event.distanceKm !== undefined) {
      found.push([text.facts.distance, `${number(event.distanceKm, lang)} km`]);
    }
    if (event.rate !== undefined) {
      found.push([text.facts.rate, number(event.rate, lang)]);
    }
    return found;
  });
</script>

<div class="detail">
  <div class="detail-steps">
    <button
      class="round"
      aria-label={text.previousEvent}
      title={text.previousEvent}
      disabled={!calendar.neighbour(-1)}
      onclick={() => calendar.step(-1)}
    >
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <path d="M10 3 5 8l5 5" />
      </svg>
    </button>
    <button
      class="round"
      aria-label={text.nextEvent}
      title={text.nextEvent}
      disabled={!calendar.neighbour(1)}
      onclick={() => calendar.step(1)}
    >
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <path d="m6 3 5 5-5 5" />
      </svg>
    </button>
  </div>

  {#if event}
    <p class="detail-kind">
      <Glyph category={categoryOf(event)} />
      {text.categories[categoryOf(event)]}
    </p>
    <h2>{event.title[lang]}</h2>
    <p class="date">{longDate(event.at, lang, zone)}</p>
    <p class="advice">
      {isWaiting
        ? text.checking
        : advice(event, sighting ?? null, calendar.place!, lang)}
    </p>
    <dl>
      {#each facts as [name, value] (name)}
        <div>
          <dt>{name}</dt>
          <dd>{value}</dd>
        </div>
      {/each}
    </dl>
  {/if}
</div>
