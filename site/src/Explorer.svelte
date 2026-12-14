<script lang="ts">
  import { calendar, views, type View } from "./calendar.svelte";
  import Detail from "./Detail.svelte";
  import { isDateOnly } from "./events";
  import Timeline from "./Timeline.svelte";
  import Globe from "./views/Globe.svelte";
  import Orrery from "./views/Orrery.svelte";
  import Year from "./views/Year.svelte";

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

<section class="explorer frame" id="explore" data-view={calendar.view}>
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div class="tabbar" role="tablist" aria-label={text.views} onkeydown={steer}>
    {#each views as view (view)}
      <button
        id={tabId(view)}
        role="tab"
        aria-selected={view === calendar.view}
        aria-controls="panel"
        tabindex={view === calendar.view ? 0 : -1}
        onclick={() => (calendar.view = view)}>{text[view]}</button
      >
    {/each}
  </div>

  <div class="stage-split">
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

    <Detail />

    {#if calendar.selected && calendar.place && calendar.view !== "calendar"}
      <Timeline />
    {/if}
  </div>
</section>
