// Recording sandbox: short test takes recorded on this computer (not on the
// microphone), each kept with the settings the mic had when it was made.
// Takes live in the webview's IndexedDB, so they survive restarts and never
// leave the machine.
//
// A take: { id, createdAt, durationMs, mimeType, blob, input, device, snapshot }
// where `snapshot` is { key: [{ id, label, value }], other: [{ id, label, value }] }.

/** Whether this webview can record at all (the Linux one, WebKitGTK, can't). */
export const canRecord = !!globalThis.navigator?.mediaDevices?.getUserMedia && "MediaRecorder" in globalThis;

const DB_NAME = "djimic-sandbox";
const STORE = "takes";

function open() {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(DB_NAME, 1);
    req.onupgradeneeded = () => req.result.createObjectStore(STORE, { keyPath: "id" });
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

async function run(mode, fn) {
  const db = await open();
  try {
    return await new Promise((resolve, reject) => {
      const tx = db.transaction(STORE, mode);
      const req = fn(tx.objectStore(STORE));
      tx.oncomplete = () => resolve(req?.result);
      tx.onerror = () => reject(tx.error);
      tx.onabort = () => reject(tx.error);
    });
  } finally {
    db.close();
  }
}

/** Every take, newest first. */
export async function listTakes() {
  const all = (await run("readonly", (s) => s.getAll())) ?? [];
  return all.sort((a, b) => b.createdAt - a.createdAt);
}

export const saveTake = (take) => run("readwrite", (s) => s.put(take));
export const deleteTake = (id) => run("readwrite", (s) => s.delete(id));
export const deleteAllTakes = () => run("readwrite", (s) => s.clear());

const optionLabel = (def, value) => def?.options?.find((o) => o.value === value)?.label ?? value;

/**
 * What the mic is set to right now, split into the few settings shown on
 * every take (`key`) and the rest (`other`).
 */
export function snapshotSettings({ device, status, settings, values, t }) {
  const defs = Object.fromEntries((settings ?? []).map((s) => [s.id, s]));
  const txs = (status?.tx ?? []).map((tx, i) => (tx ? { tx, slot: i + 1 } : null)).filter(Boolean);
  const option = (def, value) => t(String(optionLabel(def, value) ?? ""));
  const perTx = (id, fmt = (v) => option(defs[id], v)) =>
    txs
      .map(({ tx, slot }) => (tx.settings?.[id] != null ? `${txs.length > 1 ? `TX${slot} ` : ""}${fmt(tx.settings[id])}` : null))
      .filter(Boolean)
      .join(" · ");

  const key = [];
  const names = txs.map(({ tx, slot }) => `${tx.product_name ?? device?.model_name ?? "TX"} (TX${slot})`);
  key.push({ id: "mic", label: t("Mic"), value: names.join(", ") || device?.model_name || "—" });

  let gain = perTx("tx-gain", (v) => option(defs["tx-gain"], v));
  if (!gain && status?.gain_dial != null) gain = `${status.gain_dial > 0 ? "+" : ""}${status.gain_dial} dB`;
  key.push({ id: "gain", label: t("Gain"), value: gain || "—" });

  const tone = perTx("voice-tone");
  key.push({ id: "voice-tone", label: t("Voice tone"), value: tone || "—" });

  const ncPower = values?.["noise-cancel-power"];
  const ncMode = values?.["noise-cancel"];
  let nc = "—";
  if (ncPower != null) nc = ncPower === "on" ? [t("On"), option(defs["noise-cancel"], ncMode)].filter(Boolean).join(" · ") : t("Off");
  else if (status?.nc_enabled != null) nc = status.nc_enabled ? t("On") : t("Off");
  key.push({ id: "nc", label: t("Noise cancelling"), value: nc });

  const skip = new Set(["noise-cancel-power", "noise-cancel", "voice-tone", "tx-gain", "mute", "record"]);
  const other = [];
  for (const s of settings ?? []) {
    if (skip.has(s.id)) continue;
    const v = values?.[s.id];
    if (v != null) other.push({ id: s.id, label: t(s.label), value: option(s, v) });
  }
  return { key, other };
}
