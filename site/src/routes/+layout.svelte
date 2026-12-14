<script lang="ts">
  import "@risinghq/ui/theme.css";
  import "@risinghq/ui/theme/components.css";
  import "../tokens.css";
  import "../app.css";
  import type { Snippet } from "svelte";
  import { afterNavigate, replaceState } from "$app/navigation";
  import { page } from "$app/state";
  import AddDialog from "../AddDialog.svelte";
  import { calendar, type Route } from "../calendar.svelte";
  import Header from "../Header.svelte";

  const SOURCE = "https://github.com/risinghq/lunario";

  const { children }: { children: Snippet } = $props();

  void calendar.start();

  const { text } = $derived(calendar);
  const path = $derived(page.url.pathname);
  const route = $derived(
    (page.route.id?.replace(/(?<=.)\/$/, "") ?? "/") as Route,
  );
  const title = $derived.by(() => {
    const place = calendar.place?.name[calendar.lang];
    return `${text.title} ${calendar.year}${place ? `, ${place}` : ""}`;
  });

  // The router refuses to rewrite the address before it has started.
  let isRouted = $state(false);
  afterNavigate(() => (isRouted = true));

  $effect(() => {
    document.documentElement.lang = calendar.lang;
  });

  $effect(() => {
    if (isRouted && calendar.place) {
      replaceState(path + calendar.query(route), {});
    }
  });
</script>

<svelte:head>
  <title>{title}</title>
  <link rel="canonical" href="https://opensource.rising.sh{path}" />
</svelte:head>

<Header />

<main>
  {@render children()}
</main>

<footer class="footer">
  <p><b>lunario</b> {text.tagline}</p>
  <a href={SOURCE}>{text.source}</a>
</footer>

<AddDialog />
