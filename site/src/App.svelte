<script lang="ts">
  import { calendar, views, type View } from "./calendar.svelte";
  import Controls from "./Controls.svelte";
  import Detail from "./Detail.svelte";
  import { isDateOnly } from "./events";
  import EventList from "./EventList.svelte";
  import Timeline from "./Timeline.svelte";
  import Globe from "./views/Globe.svelte";
  import Orrery from "./views/Orrery.svelte";
  import Year from "./views/Year.svelte";

  const PAPER = "https://doi.org/10.15381/rif.29i1.31971";
  const SOURCE = "https://github.com/risinghq/lunario";

  void calendar.start();

  const { text } = $derived(calendar);

  const legend = $derived.by(() => {
    const event = calendar.selected;
    if (!event || isDateOnly(event)) return text.legend.none;
    if (event.kind === "solar_eclipse") return text.legend.solar;
    return event.kind === "lunar_eclipse"
      ? text.legend.lunar
      : text.legend.region;
  });
  const isShaded = $derived(legend !== text.legend.none);

  $effect(() => {
    document.documentElement.lang = calendar.lang;
    const place = calendar.place?.name[calendar.lang];
    document.title = `${text.title} ${calendar.year}${place ? `, ${place}` : ""}`;
    if (calendar.selected) {
      history.replaceState(null, "", calendar.link());
    }
  });

  function steer(event: KeyboardEvent & { currentTarget: HTMLElement }) {
    const turn = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    if (!turn) return;
    const next =
      (views.indexOf(calendar.view) + turn + views.length) % views.length;
    calendar.view = views[next]!;
    const tabs = event.currentTarget.querySelectorAll<HTMLElement>("button");
    tabs[next]!.focus();
  }

  const tabId = (view: View) => `tab-${view}`;
</script>

<main class="app">
  <Controls />

  <div class="view" data-view={calendar.view}>
    <!-- svelte-ignore a11y_interactive_supports_focus -->
    <div
      class="tabs"
      data-slot="tabs-list"
      role="tablist"
      aria-label={text.views}
      onkeydown={steer}
    >
      {#each views as view (view)}
        <button
          id={tabId(view)}
          role="tab"
          data-slot="tabs-tab"
          data-selected={view === calendar.view || undefined}
          aria-selected={view === calendar.view}
          aria-controls="panel"
          tabindex={view === calendar.view ? 0 : -1}
          onclick={() => (calendar.view = view)}>{text[view]}</button
        >
      {/each}
    </div>

    <div
      id="panel"
      class="panel"
      role="tabpanel"
      aria-labelledby={tabId(calendar.view)}
    >
      {#if calendar.place}
        {#if calendar.view === "globe"}
          <Globe />
          <p class="legend" data-shaded={isShaded || undefined}>
            {legend}. {text.drag}
          </p>
        {:else if calendar.view === "system"}
          <Orrery />
          <p class="legend">{text.dragSystem}</p>
        {:else}
          <Year />
        {/if}
      {/if}
    </div>

    {#if calendar.selected && calendar.place}
      {#if calendar.view !== "calendar"}<Timeline />{/if}
      <Detail event={calendar.selected} />
    {/if}
  </div>

  <EventList />

  <footer class="credits">
    <details>
      <summary>{text.credits}</summary>
      <p>
        {text.method}
        <a href={PAPER}>Vera Cervantes, Fabián Vásquez, Gonzales Quevedo (2026)</a
        >. {text.eclipseCredit}
        {text.mapCredit}
      </p>
    </details>
    <a href={SOURCE}>{text.source}</a>
  </footer>
</main>
