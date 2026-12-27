// run.sh puts this before each script: qa_sleep ends early once the app is idle, so `wait(1500)` is a ceiling, not a cost.
// Idle: the app has loaded (a command answered), no command in flight, no short timer pending, no animation running,
// and no DOM change or scroll for QUIET ms. Waits up to 200 ms are polls and are left alone.
// `qa_sleep` with `{ ms, real: true }` always sleeps in full, for checks about time itself.
(() => {
  const QUIET = 120, { fetch, setTimeout, clearTimeout, setInterval } = window, timers = new Set();
  let calls = 0, started = false, last = performance.now();
  const touch = () => { last = performance.now(); };
  const moving = () => document.getAnimations().some(a => a.playState === 'running' && a.effect?.getComputedTiming().endTime !== Infinity);
  new MutationObserver(touch).observe(document, { subtree: true, childList: true, attributes: true, characterData: true });
  addEventListener('scroll', touch, true);
  window.setTimeout = (run, ms = 0, ...args) => {
    const id = setTimeout(() => { timers.delete(id); touch(); run(...args); }, ms);
    if (ms <= 1000) timers.add(id);
    return id;
  };
  window.clearTimeout = id => { timers.delete(id); clearTimeout(id); };
  // The app looks for outside writes every 2 s; here every 50 ms, so what a script writes by itself shows up at once.
  window.setInterval = (run, ms, ...args) => setInterval(run, ms === 2000 ? 50 : ms, ...args);
  window.fetch = async (url, init) => {
    if (/qa_log|data_version/.test(url)) return fetch(url, init);
    if (!String(url).includes('qa_sleep')) { calls++; try { return await fetch(url, init); } finally { calls--; started = true; touch(); } }
    const { ms, real } = JSON.parse(init.body), end = performance.now() + ms;
    if (real || ms <= 200) return fetch(url, init);
    touch(); // whatever the script just did gets QUIET ms to show an effect
    for (;;) {
      const reply = await fetch(url, { ...init, body: '{"ms":20}' });
      if (performance.now() >= end || (started && !calls && !timers.size && !moving() && performance.now() - last >= QUIET)) return reply;
    }
  };
})();
