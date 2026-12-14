<script lang="ts">
  import { calendar } from "../../calendar.svelte";
  import Explorer from "../../Explorer.svelte";
  import Where from "../../Where.svelte";
</script>

<h1 class="sr-only">{calendar.text.nav.explore}</h1>
<Where />
<Explorer />
