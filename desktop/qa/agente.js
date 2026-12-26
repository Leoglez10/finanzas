// While an agent works the app says so; when it stops, what it did is listed with a link to it.
// qa/run.sh starts the agent: a real finanzas-mcp on the same demo database (QA_AGENT=1).
(async () => {
  const { invoke } = window.__TAURI_INTERNALS__;
  const wait = ms => invoke('qa_sleep', { ms });
  const say = (ok, msg) => invoke('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const text = s => document.querySelector(s)?.textContent.replace(/\s+/g, ' ').trim() ?? '';
  const until = async check => { for (let i = 0; i < 150; i++) { if (check()) return true; await wait(200); } return false; };
  try {
    say(await until(() => text('.agent').includes('Claude está usando Finanzas')), 'it says who is working');
    say(await until(() => text('.agent').includes('Claude terminó')), `then what it did: ${text('.agent')}`);
    say(text('.agent').includes('Nuevo: Amazon') && text('.agent').includes('$319.00'), 'with its name and amount');
    if (window.__shot) return invoke('qa_log', { line: 'DONE' });
    document.querySelector('.agent li button').click();
    say(await until(() => text('dialog.detail[open]').includes('Philips OneBlade')), 'Ver opens that movement');
    say(!text('.agent').includes('Amazon') && location.hash === '#movimientos', `the notice is gone: ${location.hash}`);
  } catch (e) { say(false, String(e?.stack ?? e)); }
  invoke('qa_log', { line: 'DONE' });
})();
