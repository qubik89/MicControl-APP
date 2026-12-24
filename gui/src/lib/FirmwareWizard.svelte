<script>
  // Updating a DJI Mic 2 or DJI Mic (2021) with DJI's own firmware file: the
  // user downloads the .bin from dji.com, this copies it to the root of the
  // unit's USB drive and checks it, and the unit installs it once unplugged.
  // The Mic 3 and the Mic Mini are updated by DJI Mimo instead.
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { t, tError } from "./i18n.js";
  import { dismiss } from "./dismiss.js";
  import { table, latestOf } from "./firmwareCheck.js";
  import { openFirmwarePage, firmwareDrives, firmwarePickFile, firmwareInstall, firmwareEject, firmwareReveal } from "./api.js";

  let { onclose, initial = null } = $props();

  const MODELS = [
    { id: "mic-2", name: "DJI Mic 2" },
    { id: "mic-1", name: "DJI Mic (2021)" },
  ];

  let stage = $state(0); // 0 model, 1 file, 2 drive, 3 done
  // The wizard is created each time it opens: `initial` only seeds the choice.
  // svelte-ignore state_referenced_locally
  let model = $state(initial);
  let file = $state(null);
  let drives = $state([]);
  let drive = $state(null);
  let copying = $state(false);
  let progress = $state(0);
  let result = $state(null);
  let error = $state(null);
  let ejected = $state(false);
  let ejectError = $state(null);

  const modelName = $derived(MODELS.find((m) => m.id === model)?.name ?? "");
  const latest = $derived(latestOf($table, model));
  const fileName = $derived(file ? file.split(/[\\/]/).pop() : "");
  const chosen = $derived(drives.find((d) => d.path === drive) ?? null);
  const stages = $derived([$t("Model"), $t("Firmware file"), $t("Drive"), $t("Update")]);

  // No usable drive after a while: the unit may show up as a media device
  // (no drive letter, or not at all on a Mac) instead of a drive.
  let waited = $state(0);
  const noDrive = $derived(!drives.some((d) => !d.needs_mimo));

  // Drives come and go as units are plugged in: look again every 2 s.
  $effect(() => {
    if (stage !== 2) return;
    let alive = true;
    const t0 = Date.now();
    waited = 0;
    const poll = async () => {
      try {
        const list = await firmwareDrives();
        if (!alive) return;
        waited = Math.floor((Date.now() - t0) / 1000);
        drives = list;
        if (drive && !list.some((d) => d.path === drive)) drive = null;
        if (!drive) {
          const usable = list.filter((d) => !d.needs_mimo);
          if (usable.length === 1) drive = usable[0].path;
        }
      } catch {
        // The next poll tries again.
      }
    };
    poll();
    const timer = setInterval(poll, 2000);
    return () => {
      alive = false;
      clearInterval(timer);
    };
  });

  onMount(() => {
    const off = listen("firmware-progress", (e) => {
      const { done, total } = e.payload;
      progress = total ? done / total : 0;
    });
    return () => off.then((f) => f());
  });

  function errorText(e) {
    switch (e?.kind) {
      case "not-bin":
        return $t("Choose the .bin file downloaded from dji.com. If the download is a .zip, unzip it first.");
      case "bad-file":
        return $t("Couldn't read the firmware file: {detail}", { detail: $tError(e.detail) });
      case "not-a-drive":
        return $t("That drive is no longer connected.");
      case "needs-mimo":
        return $t("This is a {model}: it's updated with the DJI Mimo app, not with a file.", { model: e.detail || "DJI Mic 3" });
      case "same-file":
        return $t("That file is already on the unit's drive. Choose the copy you downloaded.");
      case "exists":
        return $t("The drive already has a different file called {name}. Delete it from the drive and try again.", { name: e.detail });
      case "no-space":
        return $t("There isn't enough free space on the drive. Free some space and try again.");
      case "mismatch":
        return $t("The copy on the drive doesn't match the downloaded file. Try again, or with another cable or USB port.");
      default:
        return $tError(e?.detail ?? e ?? "");
    }
  }

  async function pick() {
    error = null;
    const path = await firmwarePickFile().catch(() => null);
    if (!path) return;
    if (!/\.bin$/i.test(path)) {
      error = { kind: "not-bin" };
      return;
    }
    file = path;
  }

  async function install() {
    if (!file || !chosen || chosen.needs_mimo) return;
    error = null;
    copying = true;
    progress = 0;
    try {
      result = await firmwareInstall(file, chosen.path);
      stage = 3;
    } catch (e) {
      error = e;
    } finally {
      copying = false;
    }
  }

  async function eject() {
    ejectError = null;
    try {
      await firmwareEject(chosen.path);
      ejected = true;
    } catch (e) {
      ejectError = $tError(e);
    }
  }

  function close() {
    if (!copying) onclose?.();
  }

  function onkeydown(e) {
    if (e.key === "Escape") close();
  }
</script>

<svelte:window {onkeydown} />

<div class="overlay" use:dismiss={close} role="presentation">
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <div class="modal" onclick={(e) => e.stopPropagation()} role="dialog" tabindex="-1" aria-modal="true" aria-label={$t("Update the firmware")}>
    <header>
      <h2>{$t("Update the firmware")}</h2>
      <button class="x" onclick={close} disabled={copying} aria-label={$t("Close")}>×</button>
    </header>

    <ol class="stages" aria-label={$t("Steps")}>
      {#each stages as label, i}
        <li class:done={stage > i} class:now={stage === i}>
          <span class="num">
            {#if stage > i}
              <svg viewBox="0 0 24 24" width="12" height="12"><path d="M5 12.5l4.2 4.2L19 7" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" /></svg>
            {:else}{i + 1}{/if}
          </span>
          <span class="label">{label}</span>
        </li>
      {/each}
    </ol>

    <div class="copy" aria-live="polite">
      {#if stage === 0}
        <p>{$t("Install DJI's official firmware on a DJI Mic 2 or a DJI Mic (2021). You download the file from dji.com; this app puts it on the unit and checks the copy.")}</p>
        <div class="models">
          {#each MODELS as m}
            <button class="model" class:sel={model === m.id} onclick={() => (model = m.id)}>{m.name}</button>
          {/each}
        </div>
        {#if latest}
          <p class="latest">
            {$t("Latest firmware: {version} ({date}). The receiver shows the installed version in its settings.", { version: latest.version, date: latest.date ?? "" })}
          </p>
        {/if}
        <p class="aside">{$t("DJI Mic 3, DJI Mic Mini and DJI Mic Mini 2: update them with the DJI Mimo app on your phone.")}</p>
        <div class="actions">
          <button class="primary" disabled={!model} onclick={() => (stage = 1)}>{$t("Next")}</button>
          <button class="ghost" onclick={close}>{$t("Cancel")}</button>
        </div>
      {:else if stage === 1}
        <ol class="howto">
          <li>
            <span class="n">1</span>
            <span>
              {$t("Download the latest firmware from the {model} downloads page.", { model: modelName })}
              <button class="link" onclick={() => openFirmwarePage(model).catch(() => {})}>{$t("Open dji.com")}</button>
            </span>
          </li>
          <li><span class="n">2</span><span>{$t("If the download is a .zip, unzip it. If there's one file for the transmitter and one for the receiver, use the one for the unit you're updating.")}</span></li>
          <li><span class="n">3</span><span>{$t("Choose the .bin file.")}</span></li>
        </ol>
        <div class="file">
          <button class="ghost boxed" onclick={pick}>{file ? $t("Choose another file") : $t("Choose the .bin file")}</button>
          {#if file}<span class="fname" title={file}>{fileName}</span>{/if}
        </div>
        {#if error}<p class="error">{errorText(error)}</p>{/if}
        <div class="actions">
          <button class="primary" disabled={!file} onclick={() => ((error = null), (stage = 2))}>{$t("Next")}</button>
          <button class="ghost" onclick={() => ((error = null), (stage = 0))}>{$t("Back")}</button>
        </div>
      {:else if stage === 2}
        <p>
          {model === "mic-2"
            ? $t("Connect the transmitter or the receiver to this computer with a USB-C cable. Take the phone adapter off the receiver first. Update one unit at a time.")
            : $t("Connect the transmitter or the receiver to this computer with a USB-C cable. Update one unit at a time.")}
        </p>
        {#if drives.length === 0}
          <div class="status"><span class="radar"></span>{$t("Waiting for the unit's drive…")}</div>
        {:else}
          <ul class="drives" role="radiogroup" aria-label={$t("Drive")}>
            {#each drives as d}
              <li>
                <label class:disabled={d.needs_mimo}>
                  <input type="radio" name="drive" value={d.path} bind:group={drive} disabled={d.needs_mimo || copying} />
                  <span class="dname">{d.name}</span>
                  {#if d.model}<span class="tag">{d.model}</span>{:else if d.dji_transmitter}<span class="tag">DJI</span>{/if}
                  <span class="dpath">{d.path}</span>
                </label>
                {#if d.needs_mimo}
                  <p class="hint">{$t("Update this one with the DJI Mimo app.")}</p>
                {:else if d.bins.length}
                  <p class="hint">{$t("Already has: {files}", { files: d.bins.join(", ") })}</p>
                {/if}
              </li>
            {/each}
          </ul>
          <p class="aside">{$t("Pick the unit's drive, not a memory stick or a backup disk.")}</p>
        {/if}
        {#if noDrive && waited >= 10}
          <div class="tips">
            <strong>{$t("The unit doesn't show up as a drive?")}</strong>
            <ul>
              <li>{$t("Use a USB-C data cable (some only charge) and switch the unit on.")}</li>
              <li>{$t("If it appears in File Explorer without a drive letter, or in another app, copy the .bin to the top level of its storage by hand.")}</li>
            </ul>
            <button class="link" onclick={() => firmwareReveal(file).catch(() => {})}>{$t("Show the .bin file")}</button>
          </div>
        {/if}
        {#if copying}
          <div class="bar" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(progress * 100)}>
            <span style:width="{progress * 100}%"></span>
          </div>
          <p class="aside">{$t("Copying and checking {file}…", { file: fileName })}</p>
        {/if}
        {#if error}<p class="error">{errorText(error)}</p>{/if}
        <div class="actions">
          <button class="primary" disabled={!chosen || chosen.needs_mimo || copying} onclick={install}>{$t("Copy to the unit")}</button>
          <button class="ghost" disabled={copying} onclick={() => ((error = null), (stage = 1))}>{$t("Back")}</button>
        </div>
      {:else}
        <h3>{result?.already_there ? $t("The firmware was already on the unit") : $t("Firmware copied and checked")}</h3>
        {#if result?.other_bins?.length}
          <p class="note">
            {$t("The drive also has {files}. Delete it so the unit doesn't install it instead.", { files: result.other_bins.join(", ") })}
          </p>
        {/if}
        <ol class="howto">
          <li class:past={ejected}>
            <span class="n">1</span>
            <span>
              {$t("Eject the drive.")}
              {#if !ejected}<button class="link" onclick={eject}>{$t("Eject now")}</button>{:else}<strong>{$t("Ejected")}</strong>{/if}
            </span>
          </li>
          <li><span class="n">2</span><span>{$t("Unplug the unit. The update starts by itself: the status light blinks red and green.")}</span></li>
          <li><span class="n">3</span><span>{$t("Don't switch it off or plug it in until the light stops blinking.")}</span></li>
          <li><span class="n">4</span><span>{$t("To update another unit, connect it and run this again.")}</span></li>
        </ol>
        {#if ejectError}<p class="error">{$t("Couldn't eject the drive: {detail}", { detail: ejectError })}</p>{/if}
        <p class="aside">{$t("If the update fails, download the firmware again, restart the unit and repeat the steps.")}</p>
        <div class="actions">
          <button class="primary" onclick={close}>{$t("Done")}</button>
          <button class="ghost" onclick={() => ((stage = 2), (result = null), (ejected = false), (drive = null))}>{$t("Another unit")}</button>
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(8, 10, 14, 0.5);
    display: grid;
    place-items: center;
    padding: 24px;
    z-index: 50;
  }
  .modal {
    width: min(560px, 100%);
    max-height: 90vh;
    overflow-y: auto;
    background: var(--bg-panel);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    box-shadow: var(--shadow);
    padding: 20px 22px 22px;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h2 {
    margin: 0;
    font-size: 17px;
  }
  h3 {
    margin: 0 0 10px;
    font-size: 16px;
    font-weight: 600;
  }
  .x {
    border: none;
    background: transparent;
    color: var(--text-dim);
    font-size: 22px;
    line-height: 1;
  }
  .stages {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
    margin: 14px 0 12px;
    padding: 0;
    list-style: none;
  }
  .stages li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-top: 10px;
    color: var(--faint);
    font-size: 12px;
    border-top: 2px solid var(--line2);
  }
  .stages li.now {
    color: var(--text);
    border-color: var(--inv);
  }
  .stages li.done {
    color: var(--dim);
    border-color: var(--good);
  }
  .num {
    width: 20px;
    height: 20px;
    flex: 0 0 auto;
    display: grid;
    place-items: center;
    border-radius: 50%;
    border: 1.5px solid currentColor;
    font-family: var(--mono);
    font-size: 10.5px;
    font-weight: 600;
  }
  .now .num {
    background: var(--inv);
    border-color: var(--inv);
    color: var(--invInk);
  }
  .done .num {
    background: var(--good);
    border-color: var(--good);
    color: #fff;
  }
  p {
    line-height: 1.5;
    margin: 0 0 12px;
  }
  .aside {
    color: var(--dim);
    font-size: 12.5px;
  }
  .latest {
    margin-top: -2px;
    font-size: 12.5px;
  }
  .models {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-bottom: 12px;
  }
  .model {
    height: 48px;
    border: 1.5px solid var(--line2);
    border-radius: 12px;
    background: var(--raise);
    color: var(--text);
    font-weight: 500;
  }
  .model.sel {
    border-color: var(--inv);
    box-shadow: inset 0 0 0 1px var(--inv);
  }
  .howto {
    margin: 0 0 14px;
    padding: 0;
    list-style: none;
    display: grid;
    gap: 10px;
  }
  .howto li {
    display: flex;
    gap: 10px;
    line-height: 1.45;
  }
  .howto li.past {
    color: var(--dim);
  }
  .n {
    width: 20px;
    height: 20px;
    flex: 0 0 auto;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: var(--raise);
    font-family: var(--mono);
    font-size: 10.5px;
    font-weight: 600;
  }
  .link {
    border: none;
    background: transparent;
    padding: 0 0 0 4px;
    color: var(--text);
    font-weight: 600;
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .file {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 14px;
    min-width: 0;
  }
  .fname {
    font-family: var(--mono);
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .drives {
    margin: 0 0 10px;
    padding: 0;
    list-style: none;
    display: grid;
    gap: 6px;
  }
  .drives label {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border-radius: 10px;
    background: var(--raise);
    cursor: pointer;
    min-width: 0;
  }
  .drives label.disabled {
    opacity: 0.55;
    cursor: default;
  }
  .dname {
    font-weight: 500;
  }
  .dpath {
    margin-left: auto;
    color: var(--faint);
    font-family: var(--mono);
    font-size: 11px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tag {
    padding: 1px 6px;
    border-radius: 6px;
    border: 1px solid var(--line2);
    color: var(--dim);
    font-size: 11px;
  }
  .hint {
    margin: 4px 12px 0;
    color: var(--dim);
    font-size: 12px;
  }
  .status {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 14px;
    color: var(--dim);
  }
  .radar {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--dim);
    animation: pulse 1.4s ease-in-out infinite;
  }
  @keyframes pulse {
    50% {
      opacity: 0.25;
    }
  }
  .tips {
    margin: 0 0 14px;
    padding: 10px 12px;
    border-radius: 10px;
    background: var(--raise);
    font-size: 12.5px;
    line-height: 1.45;
  }
  .tips ul {
    margin: 6px 0;
    padding-left: 18px;
  }
  .tips .link {
    padding: 0;
  }
  .bar {
    height: 6px;
    border-radius: 3px;
    background: var(--track);
    overflow: hidden;
    margin: 6px 0 8px;
  }
  .bar span {
    display: block;
    height: 100%;
    background: var(--good);
    transition: width 0.1s linear;
  }
  .note {
    padding: 8px 12px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--warn) 14%, transparent);
  }
  .error {
    padding: 10px 12px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--rec) 12%, transparent);
  }
  .actions {
    display: flex;
    gap: 6px;
  }
  .actions button,
  .boxed {
    height: 34px;
    padding: 0 16px;
    border: none;
    border-radius: 10px;
    font-weight: 500;
  }
  .boxed {
    flex: 0 0 auto;
    border: 1px solid var(--line2);
    color: var(--text);
  }
  .primary {
    background: var(--inv);
    color: var(--invInk);
  }
  .primary:disabled {
    opacity: 0.4;
  }
  .ghost {
    background: transparent;
    color: var(--dim);
  }
  .ghost:hover {
    background: var(--raise);
    color: var(--text);
  }
  @media (max-width: 520px) {
    .stages .label {
      display: none;
    }
    .models {
      grid-template-columns: 1fr;
    }
    .dpath {
      display: none;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .radar {
      animation: none;
    }
  }
</style>
