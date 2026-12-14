<script lang="ts">
  import { canAdd } from "./actions";
  import { adding } from "./adding.svelte";
  import AddDialog from "./AddDialog.svelte";
  import { calendar } from "./calendar.svelte";
  import EventList from "./EventList.svelte";
  import Explorer from "./Explorer.svelte";
  import Header from "./Header.svelte";
  import Hero from "./Hero.svelte";
  import Questions from "./Questions.svelte";

  const SOURCE = "https://github.com/risinghq/lunario";

  void calendar.start();

  const { text } = $derived(calendar);

  $effect(() => {
    document.documentElement.lang = calendar.lang;
    const place = calendar.place?.name[calendar.lang];
    document.title = `${text.title} ${calendar.year}${place ? `, ${place}` : ""}`;
    if (calendar.selected) {
      history.replaceState(null, "", calendar.link());
    }
  });
</script>

<Header />

<main>
  <Hero />
  <Explorer />
  <EventList />
  <Questions />

  <section class="close">
    <h2>{text.closeTitle}</h2>
    <p>{text.closeLead}</p>
    <button class="primary" disabled={!canAdd()} onclick={() => adding.show()}
      >{text.add}</button
    >
  </section>
</main>

<footer class="footer">
  <p><b>lunario</b> {text.tagline}</p>
  <a href={SOURCE}>{text.source}</a>
</footer>

<AddDialog />
