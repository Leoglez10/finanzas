// "¿Ya pagaste?": one-off payment without account, the question, not yet, details, one tap, undo.
(async () => {
  const wait = ms => window.__TAURI_INTERNALS__.invoke('qa_sleep', { ms });
  const say = (ok, msg) => window.__TAURI_INTERNALS__.invoke('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const $ = s => document.querySelector(s);
  const ok = async (check, message) => { let pass = false; for (let i = 0; i < 40 && !(pass = !!(await check())); i++) await wait(100); say(pass, message()); };
  const set = (el, v, ev = 'input') => { el.value = v; el.dispatchEvent(new Event(ev, { bubbles: true })); };
  const button = (root, text) => [...root.querySelectorAll('button')].find(b => b.textContent.includes(text));
  const dlg = () => $('dialog[open]');
  const ask = name => [...(dlg()?.querySelectorAll('.ask') ?? [])].find(r => r.querySelector('.title').textContent === name);
  const open = async () => { window.__finanzas.askPayments(true); await wait(500); };
  const upcoming = name => [...document.querySelectorAll('.card .row')].find(r => r.querySelector('.date') && r.querySelector('.title')?.textContent.trim() === name);
  try {
    await wait(1200); location.hash = 'proximos'; await wait(900);
    button($('.topbar'), 'Programar').click(); await wait(400);
    set(dlg().querySelector('input[placeholder="Renta"]'), 'QA Camión');
    set(dlg().querySelector('input[placeholder="1,250.50"]'), '600');
    const [account, , repeats] = dlg().querySelectorAll('select');
    account.selectedIndex = 0; account.dispatchEvent(new Event('change', { bubbles: true }));
    repeats.selectedIndex = 0; repeats.dispatchEvent(new Event('change', { bubbles: true })); await wait(200);
    await ok(() => dlg().textContent.includes('Fecha límite') && !dlg().textContent.includes('Evitar fines de semana'), () => '“Una sola vez” asks for a deadline and hides the repeat options');
    dlg().querySelector('button[value="save"]').click(); await wait(1200);
    await ok(() => upcoming('QA Camión')?.textContent.includes('Sin cuenta'), () => 'the one-off payment is listed without account');
    await open();
    await ok(() => ask('QA Camión') && ask('Renta'), () => `the question lists what is due: ${[...(dlg()?.querySelectorAll('.ask .title') ?? [])].map(t => t.textContent)}`);
    button(ask('Renta'), 'Todavía no').click(); await wait(300);
    await ok(() => !ask('Renta') && ask('QA Camión'), () => '“Todavía no” only puts that one away');
    button(ask('QA Camión'), 'Sí, ya pagué').click(); await wait(400);
    await ok(() => dlg().textContent.includes('¿De dónde salió el dinero?'), () => 'without account it asks where the money came from');
    button(dlg(), 'Registrar').click(); await wait(300);
    await ok(() => dlg().querySelector('.err')?.textContent.includes('de dónde salió'), () => `it insists: "${dlg().querySelector('.err')?.textContent}"`);
    const source = dlg().querySelector('select'); source.selectedIndex = 1; source.dispatchEvent(new Event('change', { bubbles: true }));
    set(dlg().querySelector('input.num'), '580'); await wait(100);
    if (window.__shot) await wait(4000);
    button(dlg(), 'Registrar').click(); await wait(1200);
    await ok(() => !dlg() && !upcoming('QA Camión') && $('.toast.show')?.textContent.includes('$580.00'), () => `recorded what was really paid: "${$('.toast.show')?.textContent.trim()}"`);
    button($('.toast'), 'Deshacer').click(); await wait(1200);
    await ok(() => upcoming('QA Camión'), () => 'Deshacer brings the pending payment back');
    await open(); button(ask('Renta'), 'Sí, ya pagué').click(); await wait(1200);
    await ok(() => !ask('Renta') && ask('QA Camión') && $('.toast.show')?.textContent.includes('Renta'), () => 'with a known account one tap records it and the rest stay');
    dlg().close(); await wait(300);
    button(upcoming('QA Camión'), 'Registrar').click(); await wait(400);
    await ok(() => dlg()?.textContent.includes('¿De dónde salió el dinero?'), () => 'Registrar in Próximos asks too when there is no account');
    dlg().close(); await wait(200); location.hash = 'suscripciones'; await wait(900);
    await ok(() => !$('.page').textContent.includes('QA Camión'), () => 'a one-off payment is not a subscription');
    location.hash = 'proximos'; await wait(700); await open(); await wait(300);
  } catch (e) { say(false, 'exception: ' + e); }
  window.__TAURI_INTERNALS__.invoke('qa_log', { line: 'DONE' });
})();
