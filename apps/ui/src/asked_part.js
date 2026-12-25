const asked = new URLSearchParams(window.location.search).get('part');
if (asked === id && window.kilatAskedPart !== id) {
  window.kilatAskedPart = id;
  const wait = (millis) => new Promise((done) => setTimeout(done, millis));
  const stop = new AbortController();
  const events = ['wheel', 'touchstart', 'pointerdown', 'keydown'];
  for (const name of events) {
    window.addEventListener(name, () => stop.abort(), { signal: stop.signal, passive: true });
  }
  await wait(100);
  document.getElementById(id)?.focus({ preventScroll: true });
  for (let turn = 0; turn < 15 && !stop.signal.aborted; turn += 1) {
    document.getElementById(id)?.scrollIntoView({ block: 'start' });
    await wait(200);
  }
  stop.abort();
}
