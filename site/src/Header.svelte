<script lang="ts">
  import { canAdd } from "./actions";
  import { adding } from "./adding.svelte";
  import { calendar } from "./calendar.svelte";

  let scrolled = $state(0);

  const { text } = $derived(calendar);
  const other = $derived(calendar.lang === "es" ? "en" : "es");
</script>

<svelte:window bind:scrollY={scrolled} />

<header class="topbar" data-raised={scrolled > 24 || undefined}>
  <div class="topbar-row">
    <a class="wordmark" href="#top">
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <path d="M8 1a7 7 0 1 0 0 14 5.4 7 0 1 1 0-14Z" />
      </svg>
      lunario
    </a>
    <nav>
      <a href="#explore">{text.nav.explore}</a>
      <a href="#dates">{text.nav.dates}</a>
      <a href="#questions">{text.nav.questions}</a>
    </nav>
    <div class="topbar-end">
      <button
        class="quiet"
        lang={other}
        aria-label={text.otherLanguage}
        onclick={() => (calendar.lang = other)}>{other.toUpperCase()}</button
      >
      <button class="primary" disabled={!canAdd()} onclick={() => adding.show()}
        >{text.add}</button
      >
    </div>
  </div>
</header>
