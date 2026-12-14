<script lang="ts">
  import { calendar, FIRST_YEAR, LAST_YEAR } from "./calendar.svelte";
  import { categories } from "./events";
  import Glyph from "./Glyph.svelte";
  import PlacePicker from "./PlacePicker.svelte";

  const years = Array.from(
    { length: LAST_YEAR - FIRST_YEAR + 1 },
    (_, index) => FIRST_YEAR + index,
  );
  const other = $derived(calendar.lang === "es" ? "en" : "es");
</script>

<header class="controls">
  <div class="heading">
    <h1>{calendar.text.title}</h1>
    <button
      data-slot="button"
      data-variant="ghost"
      lang={other}
      onclick={() => (calendar.lang = other)}
    >
      {calendar.text.otherLanguage}
    </button>
  </div>

  <div class="where">
    <PlacePicker />
    <div data-slot="field">
      <label data-slot="field-label" for="year">{calendar.text.year}</label>
      <div class="year">
        <button
          data-slot="button"
          aria-label={calendar.text.previousYear}
          disabled={calendar.year === FIRST_YEAR}
          onclick={() => calendar.openYear(calendar.year - 1)}
        >
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path d="M10 3 5 8l5 5" />
          </svg>
        </button>
        <div data-slot="native-select">
          <select
            id="year"
            data-slot="input"
            value={calendar.year}
            onchange={(event) =>
              calendar.openYear(Number(event.currentTarget.value))}
          >
            {#each years as year (year)}<option value={year}>{year}</option
              >{/each}
          </select>
        </div>
        <button
          data-slot="button"
          aria-label={calendar.text.nextYear}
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

  <div class="chips" role="group" aria-label={calendar.text.filter}>
    {#each categories as category (category)}
      <button
        class="chip"
        aria-pressed={!calendar.hidden.has(category)}
        onclick={() => calendar.toggle(category)}
      >
        <Glyph {category} />
        {calendar.text.categories[category]}
      </button>
    {/each}
  </div>

  <label class="only">
    <input type="checkbox" bind:checked={calendar.onlySeen} />
    {calendar.text.onlySeen(calendar.place?.name[calendar.lang] ?? "…")}
  </label>
</header>
