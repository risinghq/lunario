<script lang="ts">
  import { calendar } from "./calendar.svelte";
  import { isDateOnly, type Event } from "./events";
  import { angle, longDate, number, offset, time } from "./format";
  import { advice } from "./text";

  let { event }: { event: Event } = $props();

  const { text, lang } = $derived(calendar);
  const place = $derived(calendar.place!);
  const sighting = $derived(calendar.sighting(event));
  const isWaiting = $derived(sighting === undefined && !isDateOnly(event));

  const facts = $derived.by(() => {
    const found: [string, string][] = [
      [
        text.facts.exact,
        `${time(event.at, lang, place.zone)} (${offset(event.at, lang, place.zone)})`,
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

<section class="detail">
  <div>
    <h2>{event.title[lang]}</h2>
    <p class="date">{longDate(event.at, lang, place.zone)}</p>
    <p class="advice">
      {isWaiting
        ? text.checking
        : advice(event, sighting ?? null, place, lang)}
    </p>
  </div>
  <dl>
    {#each facts as [name, value] (name)}
      <div>
        <dt>{name}</dt>
        <dd>{value}</dd>
      </div>
    {/each}
  </dl>
</section>
