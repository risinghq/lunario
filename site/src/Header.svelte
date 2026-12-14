<script lang="ts">
  import { page } from "$app/state";
  import { calendar } from "./calendar.svelte";

  const LINKS = [
    ["/explore", "explore"],
    ["/dates", "dates"],
    ["/about", "questions"],
  ] as const;

  let scrolled = $state(0);

  const { text } = $derived(calendar);
  const other = $derived(calendar.lang === "es" ? "en" : "es");
</script>

<svelte:window bind:scrollY={scrolled} />

<header class="topbar" data-raised={scrolled > 24 || undefined}>
  <div class="topbar-row">
    <a class="wordmark" href={calendar.href("/")}>
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <path d="M8 1a7 7 0 1 0 0 14 5.4 7 0 1 1 0-14Z" />
      </svg>
      lunario
    </a>
    <nav>
      {#each LINKS as [route, label] (route)}
        <a
          href={calendar.href(route)}
          aria-current={page.route.id?.startsWith(route) ? "page" : undefined}
          >{text.nav[label]}</a
        >
      {/each}
    </nav>
    <div class="topbar-end">
      <button
        class="quiet"
        lang={other}
        aria-label={text.otherLanguage}
        onclick={() => (calendar.lang = other)}>{other.toUpperCase()}</button
      >
      <!-- On its own page the button would lead nowhere. -->
      {#if !page.route.id?.startsWith("/subscribe")}
        <a class="primary" href={calendar.href("/subscribe")}>{text.add}</a>
      {/if}
    </div>
  </div>
</header>
