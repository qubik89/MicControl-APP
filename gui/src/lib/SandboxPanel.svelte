<script>
  // Recording sandbox: record a short test take on this computer, play it
  // back, and see which mic settings it was made with. Nothing here touches
  // the microphone's own recording; takes stay on this machine (sandbox.js).
  import { onDestroy } from "svelte";
  import { t, locale } from "./i18n.js";
  import { dismiss } from "./dismiss.js";
  import { listTakes, saveTake, deleteTake, deleteAllTakes, snapshotSettings } from "./sandbox.js";

  let { onclose, device = null, status = null, settings = [], values = {} } = $props();

  // ---- Takes --------------------------------------------------------------------
  let takes = $state([]);
  let urls = {};
  let error = $state(null);
  let expanded = $state({});
  let confirmAll = $state(false);

  async function load() {
    try {
      const list = await listTakes();
      for (const tk of list) urls[tk.id] ??= URL.createObjectURL(tk.blob);
      takes = list;
    } catch (e) {
      error = $t("Couldn't open the sandbox's takes: {detail}", { detail: String(e) });
    }
  }
  load();

  async function remove(id) {
    if (playingId === id) stopPlayback();
    await deleteTake(id);
    if (urls[id]) URL.revokeObjectURL(urls[id]);
    delete urls[id];
    await load();
  }

  async function removeAll() {
    if (!confirmAll) {
      confirmAll = true;
      setTimeout(() => (confirmAll = false), 4000);
      return;
    }
    stopPlayback();
    await deleteAllTakes();
    for (const u of Object.values(urls)) URL.revokeObjectURL(u);
    urls = {};
    confirmAll = false;
    await load();
  }

  // A value is marked when it differs from the take recorded just before.
  function changed(i, id, value, part) {
    const prev = takes[i + 1];
    if (!prev) return false;
    const before = prev.snapshot?.[part]?.find((r) => r.id === id);
    return !before || before.value !== value;
  }
  const otherChanged = (i, tk) => (tk.snapshot?.other ?? []).some((r) => changed(i, r.id, r.value, "other"));

  // ---- Inputs -------------------------------------------------------------------
  const INPUT_KEY = "djimic.sandboxInput";
  let inputs = $state([]);
  let inputId = $state(null);
  let needsAccess = $state(false);
  const isDji = (d) => /wireless mic|dji/i.test(d?.label ?? "");
  const input = $derived(inputs.find((d) => d.deviceId === inputId) ?? null);

  async function refreshInputs() {
    try {
      const list = (await navigator.mediaDevices.enumerateDevices()).filter((d) => d.kind === "audioinput");
      needsAccess = list.length > 0 && list.every((d) => !d.label);
      inputs = list.filter((d) => d.label);
      if (!inputs.some((d) => d.deviceId === inputId)) {
        let saved = null;
        try {
          saved = localStorage.getItem(INPUT_KEY);
        } catch {}
        inputId = inputs.find((d) => d.deviceId === saved)?.deviceId ?? inputs.find(isDji)?.deviceId ?? inputs[0]?.deviceId ?? null;
      }
    } catch (e) {
      error = $t("Couldn't list this computer's microphones: {detail}", { detail: String(e) });
    }
  }
  function chooseInput(id) {
    inputId = id;
    try {
      localStorage.setItem(INPUT_KEY, id);
    } catch {}
  }
  async function allowMicrophones() {
    error = null;
    try {
      const s = await navigator.mediaDevices.getUserMedia({ audio: true });
      s.getTracks().forEach((tr) => tr.stop());
    } catch {
      error = $t("Microphone access is off. Allow it for DJI Mic Control in the system's privacy settings, under Microphone.");
    }
    await refreshInputs();
  }
  refreshInputs();
  const onDeviceChange = () => refreshInputs();
  navigator.mediaDevices?.addEventListener?.("devicechange", onDeviceChange);

  // ---- Recording ----------------------------------------------------------------
  let recording = $state(false);
  let elapsed = $state(0);
  let canvas = $state(null);
  let recorder = null;
  let stream = null;
  let chunks = [];
  let startedAt = 0;
  let raf = 0;
  let audioCtx = null;
  let history = [];

  let starting = false;
  async function start() {
    if (starting || recording) return; // a second click while the system asks for access
    starting = true;
    error = null;
    stopPlayback();
    try {
      // The computer's own voice processing is off, so a take sounds like
      // the microphone's settings and nothing else.
      const raw = { echoCancellation: false, noiseSuppression: false, autoGainControl: false };
      stream = await navigator.mediaDevices.getUserMedia({ audio: inputId ? { ...raw, deviceId: { exact: inputId } } : raw });
      if (needsAccess) refreshInputs();
      const label = stream.getAudioTracks()[0]?.label || input?.label || $t("Default input");
      const snapshot = snapshotSettings({ device, status, settings, values, t: $t });
      const mimeType = ["audio/mp4", "audio/webm;codecs=opus", "audio/webm"].find((m) => window.MediaRecorder?.isTypeSupported?.(m));
      recorder = new MediaRecorder(stream, mimeType ? { mimeType } : undefined);
      chunks = [];
      recorder.ondataavailable = (e) => e.data.size && chunks.push(e.data);
      recorder.onstop = () => finish(label, snapshot);
      recorder.start(250);
      startedAt = performance.now();
      elapsed = 0;
      history = [];
      recording = true;
      draw();
    } catch (e) {
      error = /NotAllowed|denied/i.test(String(e))
        ? $t("Microphone access is off. Allow it for DJI Mic Control in the system's privacy settings, under Microphone.")
        : $t("Couldn't start recording: {detail}", { detail: String(e) });
      teardown();
    } finally {
      starting = false;
    }
  }

  function stop() {
    if (recorder && recorder.state !== "inactive") recorder.stop();
  }

  // Scrolling bars of the live level: the one moment of motion in the panel.
  function draw() {
    audioCtx = new AudioContext();
    const analyser = audioCtx.createAnalyser();
    analyser.fftSize = 1024;
    audioCtx.createMediaStreamSource(stream).connect(analyser);
    const buf = new Float32Array(analyser.fftSize);
    const red = getComputedStyle(document.documentElement).getPropertyValue("--rec").trim() || "#ff453a";
    const tick = () => {
      elapsed = performance.now() - startedAt;
      analyser.getFloatTimeDomainData(buf);
      let peak = 0;
      for (const x of buf) peak = Math.max(peak, Math.abs(x));
      history.push(Math.min(1, Math.sqrt(peak) * 1.15));
      if (canvas) {
        const ctx = canvas.getContext("2d");
        const dpr = window.devicePixelRatio || 1;
        const w = canvas.clientWidth;
        const h = canvas.clientHeight;
        if (canvas.width !== w * dpr) (canvas.width = w * dpr), (canvas.height = h * dpr);
        ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
        ctx.clearRect(0, 0, w, h);
        const step = 4;
        const bars = Math.floor(w / step);
        history = history.slice(-bars);
        const recent = history;
        ctx.fillStyle = red;
        recent.forEach((v, i) => {
          const bh = Math.max(2, v * h);
          const x = w - (recent.length - i) * step;
          ctx.globalAlpha = 0.35 + 0.65 * (i / recent.length);
          ctx.fillRect(x, (h - bh) / 2, 2, bh);
        });
        ctx.globalAlpha = 1;
      }
      raf = requestAnimationFrame(tick);
    };
    tick();
  }

  async function finish(label, snapshot) {
    const durationMs = performance.now() - startedAt;
    const mimeType = recorder?.mimeType || chunks[0]?.type || "audio/webm";
    const blob = new Blob(chunks, { type: mimeType });
    teardown();
    if (blob.size === 0) {
      error = $t("Nothing was recorded. Check the input and try again.");
      return;
    }
    try {
      await saveTake({
        id: crypto.randomUUID(),
        createdAt: Date.now(),
        durationMs,
        mimeType,
        blob,
        input: label,
        device: device?.model_name ?? null,
        snapshot,
      });
    } catch (e) {
      error = $t("Couldn't save the take: {detail}", { detail: String(e) });
    }
    await load();
  }

  function teardown() {
    recording = false;
    cancelAnimationFrame(raf);
    audioCtx?.close();
    audioCtx = null;
    stream?.getTracks().forEach((tr) => tr.stop());
    stream = null;
  }

  // ---- Playback -----------------------------------------------------------------
  const player = new Audio();
  let playingId = $state(null);
  let paused = $state(true);
  let position = $state(0);
  let length = $state(0);
  player.ontimeupdate = () => (position = player.currentTime);
  player.onloadedmetadata = () => (length = Number.isFinite(player.duration) ? player.duration : 0);
  player.onplay = () => (paused = false);
  player.onpause = () => (paused = true);
  player.onended = () => {
    paused = true;
    position = 0;
  };

  function toggle(tk) {
    if (recording) return;
    if (playingId === tk.id) {
      player.paused ? player.play() : player.pause();
      return;
    }
    playingId = tk.id;
    position = 0;
    length = tk.durationMs / 1000;
    player.src = urls[tk.id];
    player.play().catch((e) => (error = $t("Couldn't play the take: {detail}", { detail: String(e) })));
  }
  function seek(tk, e) {
    if (playingId !== tk.id) return;
    const r = e.currentTarget.getBoundingClientRect();
    const total = length || tk.durationMs / 1000;
    player.currentTime = Math.max(0, Math.min(1, (e.clientX - r.left) / r.width)) * total;
  }
  function stopPlayback() {
    player.pause();
    playingId = null;
    position = 0;
  }

  onDestroy(() => {
    stop();
    teardown();
    player.pause();
    navigator.mediaDevices?.removeEventListener?.("devicechange", onDeviceChange);
    for (const u of Object.values(urls)) URL.revokeObjectURL(u);
  });

  function onKey(e) {
    if (e.key === "Escape" && !recording) onclose?.();
  }

  // ---- Formatting ---------------------------------------------------------------
  const clock = (ms) => {
    const s = Math.floor(ms / 1000);
    return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
  };
  const tenths = (ms) => Math.floor((ms % 1000) / 100);
  const dateFormat = $derived(new Intl.DateTimeFormat($locale, { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" }));
</script>

<svelte:window onkeydown={onKey} />

<div class="scrim" use:dismiss={() => !recording && onclose?.()} role="presentation"></div>

<aside class="drawer" aria-label={$t("Recording sandbox")}>
  <header>
    <div class="title">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" aria-hidden="true">
        <path d="M9.5 3.5h5M10.3 3.5v5.3L5.2 17.6a1.9 1.9 0 0 0 1.7 2.9h10.2a1.9 1.9 0 0 0 1.7-2.9l-5.1-8.8V3.5" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
        <path d="M8 15.2c.8-1.3 1.6-1.3 2.4 0s1.6 1.3 2.4 0 1.6-1.3 2.4 0" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
      <h2>{$t("Recording sandbox")}</h2>
    </div>
    <button class="x" onclick={onclose} disabled={recording} aria-label={$t("Close")}>
      <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" /></svg>
    </button>
  </header>
  <p class="lede">{$t("Test takes are recorded on this computer only. The microphone doesn't record anything.")}</p>

  <section class="deck" class:live={recording}>
    <button
      class="rec"
      class:on={recording}
      onclick={recording ? stop : start}
      disabled={!recording && !inputId && !needsAccess}
      aria-label={recording ? $t("Stop") : $t("Record")}
    >
      <span class="glyph"></span>
    </button>
    <div class="readout">
      <span class="clock">{clock(elapsed)}<small>.{tenths(elapsed)}</small></span>
      {#if recording}
        <canvas bind:this={canvas} class="wave"></canvas>
      {:else}
        <span class="idle">{$t("Press to record a test take")}</span>
      {/if}
    </div>
  </section>

  <div class="source">
    <span class="k">{$t("Input")}</span>
    {#if needsAccess}
      <button class="ghost" onclick={allowMicrophones}>{$t("Show this computer's microphones")}</button>
    {:else if inputs.length === 0}
      <span class="muted">{$t("No microphone found on this computer.")}</span>
    {:else}
      <select value={inputId} onchange={(e) => chooseInput(e.currentTarget.value)} disabled={recording} aria-label={$t("Input")}>
        {#each inputs as d (d.deviceId)}
          <option value={d.deviceId}>{d.label}</option>
        {/each}
      </select>
    {/if}
  </div>
  {#if input && !isDji(input)}
    <p class="note">{$t("This input isn't the DJI receiver, so takes won't sound like the mic.")}</p>
  {/if}

  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}

  <div class="takes-head">
    <span>{takes.length === 1 ? $t("1 take") : $t("{n} takes", { n: takes.length })}</span>
    {#if takes.length > 0}
      <button class="danger" class:armed={confirmAll} onclick={removeAll}>
        {confirmAll ? $t("Click again to delete all takes") : $t("Delete all")}
      </button>
    {/if}
  </div>

  <ol class="takes">
    {#each takes as tk, i (tk.id)}
      {@const active = playingId === tk.id}
      <li class="take" class:active>
        <div class="take-top">
          <button class="play" onclick={() => toggle(tk)} disabled={recording} aria-label={active && !paused ? $t("Pause") : $t("Play")}>
            {#if active && !paused}
              <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true"><rect x="2.5" y="2" width="2.4" height="8" rx="0.6" fill="currentColor" /><rect x="7.1" y="2" width="2.4" height="8" rx="0.6" fill="currentColor" /></svg>
            {:else}
              <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true"><path d="M3.5 2.2v7.6L9.8 6z" fill="currentColor" /></svg>
            {/if}
          </button>
          <div class="name">
            <b>{$t("Take {n}", { n: takes.length - i })}</b>
            <span>{dateFormat.format(new Date(tk.createdAt))}</span>
          </div>
          <span class="dur">{active ? `${clock(position * 1000)} / ` : ""}{clock(tk.durationMs)}</span>
          <button class="bin" onclick={() => remove(tk.id)} aria-label={$t("Delete take")} title={$t("Delete take")}>
            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4.5 7h15M10 11v6M14 11v6M6.5 7l.8 12.2a1.5 1.5 0 0 0 1.5 1.3h6.4a1.5 1.5 0 0 0 1.5-1.3L17.5 7M9.5 7V4.5h5V7" /></svg>
          </button>
        </div>

        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <div class="scrub" class:live={active} onclick={(e) => seek(tk, e)} role="presentation">
          <div style:width="{active ? Math.min(100, (position / (length || tk.durationMs / 1000)) * 100) : 0}%"></div>
        </div>

        <dl class="facts">
          {#each tk.snapshot?.key ?? [] as r (r.id)}
            <div class:changed={changed(i, r.id, r.value, "key")}>
              <dt>{r.label}</dt>
              <dd>{r.value}</dd>
            </div>
          {/each}
        </dl>

        {#if (tk.snapshot?.other?.length ?? 0) > 0 || tk.input}
          <button class="more" onclick={() => (expanded = { ...expanded, [tk.id]: !expanded[tk.id] })} aria-expanded={!!expanded[tk.id]}>
            <svg width="9" height="9" viewBox="0 0 12 12" class:open={expanded[tk.id]} aria-hidden="true"><path d="M4 2.5L7.5 6 4 9.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" /></svg>
            {expanded[tk.id] ? $t("Fewer settings") : $t("All settings")}
            {#if !expanded[tk.id] && otherChanged(i, tk)}<i class="dot" title={$t("Changed since the previous take")}></i>{/if}
          </button>
          {#if expanded[tk.id]}
            <dl class="facts all">
              <div>
                <dt>{$t("Recorded from")}</dt>
                <dd>{tk.input ?? "—"}</dd>
              </div>
              {#each tk.snapshot?.other ?? [] as r (r.id)}
                <div class:changed={changed(i, r.id, r.value, "other")}>
                  <dt>{r.label}</dt>
                  <dd>{r.value}</dd>
                </div>
              {/each}
            </dl>
          {/if}
        {/if}
      </li>
    {:else}
      <li class="empty">
        {$t("No takes yet. Record a few words, change a setting, record again, and compare.")}
      </li>
    {/each}
  </ol>
</aside>

<style>
  .scrim {
    position: absolute;
    inset: 0;
    z-index: 39;
    background: rgba(8, 10, 14, 0.32);
    animation: fade 0.15s ease-out;
  }
  .drawer {
    position: absolute;
    top: 40px;
    right: 0;
    bottom: 0;
    z-index: 40;
    width: min(400px, 100%);
    display: flex;
    flex-direction: column;
    padding: 18px 18px 0;
    background: var(--panel);
    border-left: 1px solid var(--line2);
    box-shadow: -24px 0 48px -24px rgba(0, 0, 0, 0.5);
    animation: slide 0.22s cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  @keyframes slide {
    from {
      transform: translateX(24px);
      opacity: 0;
    }
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .drawer,
    .scrim {
      animation: none;
    }
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .title {
    display: flex;
    align-items: center;
    gap: 9px;
    color: var(--text);
  }
  h2 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  .x {
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--dim);
  }
  .x:hover:not(:disabled) {
    background: var(--raise);
    color: var(--text);
  }
  .x:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .lede {
    margin: 6px 0 16px;
    font-size: 12px;
    line-height: 1.5;
    color: var(--dim);
  }

  /* The deck: one big record button and the readout beside it. */
  .deck {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 14px;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--bg);
    transition: border-color 0.2s;
  }
  .deck.live {
    border-color: color-mix(in srgb, var(--rec) 45%, transparent);
  }
  .rec {
    flex: 0 0 auto;
    width: 58px;
    height: 58px;
    display: grid;
    place-items: center;
    padding: 0;
    border: 2px solid var(--line2);
    border-radius: 50%;
    background: var(--panel);
    transition: border-color 0.15s, transform 0.1s;
  }
  .rec:hover:not(:disabled) {
    border-color: var(--rec);
  }
  .rec:active:not(:disabled) {
    transform: scale(0.96);
  }
  .rec:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .glyph {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    background: var(--rec);
    transition: border-radius 0.18s, width 0.18s, height 0.18s;
  }
  .rec.on {
    border-color: var(--rec);
  }
  .rec.on .glyph {
    width: 18px;
    height: 18px;
    border-radius: 4px;
  }
  .rec:focus-visible,
  .play:focus-visible,
  .bin:focus-visible,
  .more:focus-visible,
  .danger:focus-visible,
  .ghost:focus-visible,
  .x:focus-visible {
    outline: 2px solid var(--text);
    outline-offset: 2px;
  }
  .readout {
    flex: 1 1 auto;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .clock {
    font-family: var(--mono);
    font-size: 26px;
    font-weight: 500;
    letter-spacing: -0.02em;
    line-height: 1;
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }
  .clock small {
    font-size: 15px;
    color: var(--faint);
  }
  .live .clock {
    color: var(--rec);
  }
  .wave {
    width: 100%;
    height: 22px;
    display: block;
  }
  .idle {
    height: 22px;
    display: flex;
    align-items: center;
    font-size: 12px;
    color: var(--faint);
  }

  .source {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 12px;
  }
  .k {
    flex: 0 0 auto;
    font-size: 12px;
    color: var(--dim);
  }
  select {
    flex: 1 1 auto;
    min-width: 0;
    height: 30px;
    padding: 0 8px;
    border: 1px solid var(--line2);
    border-radius: 8px;
    background: var(--raise);
    color: var(--text);
    font: inherit;
    font-size: 12.5px;
  }
  .ghost {
    height: 28px;
    padding: 0 12px;
    border: 1px solid var(--line2);
    border-radius: 8px;
    background: transparent;
    color: var(--text);
    font-size: 12px;
  }
  .muted {
    font-size: 12px;
    color: var(--faint);
  }
  .note,
  .error {
    margin: 8px 0 0;
    font-size: 12px;
    line-height: 1.45;
  }
  .note {
    color: var(--warn);
  }
  .error {
    color: var(--rec);
  }

  .takes-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 20px 0 8px;
    min-height: 26px;
    font-size: 12px;
    color: var(--dim);
  }
  .danger {
    height: 26px;
    padding: 0 10px;
    border: 1px solid transparent;
    border-radius: 8px;
    background: transparent;
    color: var(--dim);
    font-size: 12px;
    transition: background 0.15s, color 0.15s, border-color 0.15s;
  }
  .danger:hover {
    color: var(--rec);
  }
  .danger.armed {
    border-color: var(--rec);
    background: color-mix(in srgb, var(--rec) 12%, transparent);
    color: var(--rec);
  }

  .takes {
    flex: 1 1 auto;
    list-style: none;
    margin: 0 -18px;
    padding: 0 18px 18px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .take {
    padding: 10px 12px 12px;
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--bg);
  }
  .take.active {
    border-color: var(--line2);
  }
  .take-top {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .play {
    flex: 0 0 auto;
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    padding: 0;
    border: none;
    border-radius: 50%;
    background: var(--inv);
    color: var(--invInk);
  }
  .play:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .name {
    flex: 1 1 auto;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.25;
  }
  .name b {
    font-size: 13px;
    font-weight: 600;
  }
  .name span {
    font-size: 11.5px;
    color: var(--faint);
  }
  .dur {
    font-family: var(--mono);
    font-size: 12px;
    color: var(--dim);
    font-variant-numeric: tabular-nums;
  }
  .bin {
    width: 26px;
    height: 26px;
    display: grid;
    place-items: center;
    padding: 0;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--faint);
  }
  .bin:hover {
    background: var(--raise);
    color: var(--rec);
  }
  .scrub {
    height: 3px;
    margin: 10px 0 8px;
    border-radius: 2px;
    background: var(--track);
    overflow: hidden;
  }
  .scrub.live {
    cursor: pointer;
  }
  .scrub div {
    height: 100%;
    background: var(--text);
  }

  .facts {
    margin: 0;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px 14px;
  }
  .facts div {
    min-width: 0;
    position: relative;
  }
  .facts dt {
    font-size: 10.5px;
    color: var(--faint);
  }
  .facts dd {
    margin: 1px 0 0;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text);
    /* Wrap instead of cutting: an ellipsis also hid the "changed" dot. */
    overflow-wrap: anywhere;
  }
  .facts div:first-child {
    grid-column: 1 / -1;
  }
  .facts .changed dd::after {
    content: "";
    display: inline-block;
    width: 6px;
    height: 6px;
    margin-left: 6px;
    border-radius: 50%;
    background: var(--warn);
    vertical-align: middle;
  }
  .facts.all {
    margin-top: 8px;
    padding-top: 8px;
    border-top: 1px solid var(--line);
  }
  .more {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-top: 8px;
    padding: 2px 0;
    border: none;
    background: transparent;
    color: var(--dim);
    font-size: 11.5px;
  }
  .more:hover {
    color: var(--text);
  }
  .more svg {
    transition: transform 0.15s;
  }
  .more svg.open {
    transform: rotate(90deg);
  }
  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--warn);
  }
  .empty {
    padding: 18px 4px;
    font-size: 12.5px;
    line-height: 1.5;
    color: var(--faint);
  }
</style>
