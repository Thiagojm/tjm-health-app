<script lang="ts">
  import type { Identity } from "$lib/api";
  let { identity = $bindable() }: { identity: Identity } = $props();
</script>

<p class="muted">O git deste computador ainda não tem nome e e-mail. Eles ficam só neste registro e aparecem nos commits.</p>
<label class="field"><span>Nome para os commits</span><input type="text" bind:value={identity.name} /></label>
<label class="field"><span>E-mail para os commits</span><input type="email" bind:value={identity.email} /></label>
