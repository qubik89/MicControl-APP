// Closes a window when its backdrop is clicked: `use:dismiss={close}` on the
// backdrop element. Clicks in the first moments are ignored, because the
// second click of a double click on the button that opened the window lands
// on the backdrop and would close it straight away.
const GRACE_MS = 500;

export function dismiss(node, close) {
  const openedAt = performance.now();
  function onclick(e) {
    if (e.target === node && performance.now() - openedAt > GRACE_MS) close?.();
  }
  node.addEventListener("click", onclick);
  return {
    update: (next) => (close = next),
    destroy: () => node.removeEventListener("click", onclick),
  };
}
