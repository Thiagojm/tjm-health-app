<script lang="ts">
  import { api, errorText, PROFILES, type Choice, type FolderInfo, type Identity, type PlanView, type Profile, type Report } from "$lib/api";
  import { label, t } from "$lib/i18n";
  import IdentityFields from "./IdentityFields.svelte";
  import PlanPreview from "./PlanPreview.svelte";
  import ReportView from "./ReportView.svelte";
  import StepIndicator from "./StepIndicator.svelte";

  let {
    folder,
    gitAvailable,
    oncancel,
    onopen,
  }: {
    folder: FolderInfo & { kind: "adoptable" };
    gitAvailable: boolean;
    oncancel: () => void;
    onopen: (path: string) => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  let names: Record<string, string> = $state(Object.fromEntries(folder.people.map((id) => [id, ""])));
  let profile: Profile = $state("lay");
  // svelte-ignore state_referenced_locally
  let git = $state(gitAvailable && folder.git_repo);
  let identityMissing = $state(false);
  let identity: Identity = $state({ name: "", email: "" });
  let plan: PlanView | null = $state(null);
  let report: Report | null = $state(null);
  let busy = $state(false);
  let error = $state("");

  async function preview() {
    busy = true;
    error = "";
    try {
      if (git) identityMissing = await api.gitIdentityMissing(folder.path);
      plan = await api.planAdopt({ path: folder.path, people: names, profile, git });
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }

  async function apply(choices: Record<string, Choice>) {
    busy = true;
    error = "";
    try {
      report = await api.applyPlan(choices, git && identityMissing ? identity : null);
      plan = null;
    } catch (e) {
      error = errorText(e);
      plan = null;
    } finally {
      busy = false;
    }
  }

  async function cancel() {
    await api.cancelPlan();
    plan = null;
  }
</script>

<div class="panel">
  <h1>{t("adopt.title")}</h1>
  <p><code>{folder.path}</code></p>
  {#if folder.sync_warning}<div class="warn">{t("sync_warning")}</div>{/if}

  {#if !report}<StepIndicator step={plan ? 2 : 1} total={2} />{/if}
  {#if report}
    <h2>{t("adopt.done")}</h2>
    <ReportView {report} />
    <div class="actions"><button class="primary" onclick={() => onopen(folder.path)}>{t("common.open_record")}</button></div>
  {:else if plan}
    <h2>{t("common.preview_title")}</h2>
    {#if git && identityMissing}<IdentityFields bind:identity />{/if}
    <PlanPreview {plan} {busy} onapply={apply} oncancel={cancel} />
  {:else}
    <p>
      {t("adopt.intro.a")} <code>people/</code> {t("adopt.intro.b")}
    </p>
    <h2>{t("adopt.people")}</h2>
    {#each folder.people as id}
      <label class="field"><span>{t("adopt.name_of")} <code>people/{id}</code></span><input type="text" placeholder={id} bind:value={names[id]} /></label>
    {/each}
    <h2>{t("adopt.profile")}</h2>
    {#each PROFILES as value}
      <label class="row"><input type="radio" bind:group={profile} {value} /> {label("profile", value)}</label>
    {/each}
    <h2>{t("adopt.git")}</h2>
    <label class="row">
      <input type="checkbox" bind:checked={git} disabled={!gitAvailable} />
      {t("adopt.git_toggle")} {folder.git_repo ? t("adopt.git_repo") : ""}
    </label>
    <div class="actions">
      <button onclick={oncancel}>{t("common.cancel")}</button>
      <button class="primary" onclick={preview} disabled={busy || folder.people.length === 0}>
        {busy ? t("adopt.computing") : t("adopt.preview")}
      </button>
    </div>
  {/if}
  {#if error}<div class="error">{error}</div>{/if}
</div>
