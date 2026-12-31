<script lang="ts">
  import { calendar } from "../calendar.svelte";
  import type { Event } from "../events";
  import { dayIn, longDate, monthName } from "../format";
  import Glyph from "../Glyph.svelte";
  import MoonDisc from "../MoonDisc.svelte";
  import { moonAge } from "../sky";

  const HOUR = 3_600_000;
  const days = Array.from({ length: 31 }, (_, index) => index + 1);
  const months = Array.from({ length: 12 }, (_, index) => index);

  const zone = $derived(calendar.place?.zone ?? "UTC");
  const south = $derived((calendar.place?.latitude ?? 0) < 0);

  const byDay = $derived.by(() => {
    const found = new Map<string, Event[]>();
    for (const event of calendar.shown) {
      const { year, month, day } = dayIn(event.at, zone);
      if (year !== calendar.year) continue;
      const key = `${month}-${day}`;
      found.set(key, [...(found.get(key) ?? []), event]);
    }
    return found;
  });

  const cells = $derived.by(() => {
    // Nine in the evening by the Sun.
    const evening = (21 - (calendar.place?.longitude ?? 0) / 15) * HOUR;
    return months.flatMap((month) =>
      days
        .filter(
          (day) =>
            new Date(Date.UTC(calendar.year, month, day)).getUTCMonth() ===
            month,
        )
        .map((day) => {
          const at = Date.UTC(calendar.year, month, day) + evening;
          return { month, day, at, age: moonAge(at) };
        }),
    );
  });

  const kinds = (events: Event[]) => [
    ...new Set(events.map((event) => event.category)),
  ];
  const describe = (at: number, events: Event[]) =>
    `${longDate(at, calendar.lang, zone)}: ${events
      .map((event) => event.title[calendar.lang])
      .join(", ")}`;
</script>

<div class="year-view">
  {#each days as day (day)}
    <span class="day-name" style:--day={day} aria-hidden="true">{day}</span>
  {/each}
  {#each months as month (month)}
    <span class="month-name" style:--month={month + 1} aria-hidden="true">
      {monthName(month, calendar.lang, "short")}
    </span>
  {/each}
  {#each cells as { month, day, at, age } (`${month}-${day}`)}
    {const events = $derived(byDay.get(`${month}-${day}`))}
    {#if events}
      <button
        class="cell"
        style:--day={day}
        style:--month={month + 1}
        title={describe(at, events)}
        aria-label={describe(at, events)}
        aria-current={(calendar.selected &&
          events.includes(calendar.selected)) ||
          undefined}
        onclick={() => calendar.select(events[0]!)}
      >
        <MoonDisc {age} {south} />
        <span class="kinds">
          {#each kinds(events) as category (category)}<Glyph
              {category}
            />{/each}
        </span>
      </button>
    {:else}
      <span class="cell" style:--day={day} style:--month={month + 1}>
        <MoonDisc {age} {south} />
      </span>
    {/if}
  {/each}
</div>
