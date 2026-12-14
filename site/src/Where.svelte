<!-- The city and the year the page is about. -->
<script lang="ts">
  import { calendar, FIRST_YEAR, LAST_YEAR } from "./calendar.svelte";
  import PlacePicker from "./PlacePicker.svelte";

  const years = Array.from(
    { length: LAST_YEAR - FIRST_YEAR + 1 },
    (_, index) => FIRST_YEAR + index,
  );
  const { text } = $derived(calendar);
</script>

<div class="where">
  <PlacePicker />
  <div data-slot="field">
    <label data-slot="field-label" for="year">{text.year}</label>
    <div class="year">
      <button
        class="nudge"
        aria-label={text.previousYear}
        disabled={calendar.year === FIRST_YEAR}
        onclick={() => calendar.openYear(calendar.year - 1)}
      >
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <path d="M10 3 5 8l5 5" />
        </svg>
      </button>
      <select
        id="year"
        value={calendar.year}
        onchange={(event) =>
          calendar.openYear(Number(event.currentTarget.value))}
      >
        {#each years as year (year)}<option value={year}>{year}</option>{/each}
      </select>
      <button
        class="nudge"
        aria-label={text.nextYear}
        disabled={calendar.year === LAST_YEAR}
        onclick={() => calendar.openYear(calendar.year + 1)}
      >
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <path d="m6 3 5 5-5 5" />
        </svg>
      </button>
    </div>
  </div>
</div>
