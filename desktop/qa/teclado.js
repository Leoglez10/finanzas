// Keyboard only: Enter on a focused Movimientos cell edits it in place and Tab/focus stay on that cell afterwards.
(async () => {
  const wait = ms => window.__TAURI_INTERNALS__.invoke('qa_sleep', { ms });
  const say = (ok, msg) => window.__TAURI_INTERNALS__.invoke('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)];
  const ok = async (check, message) => { let pass = false; for (let i = 0; i < 60 && !(pass = !!(await check())); i++) await wait(100); say(pass, message); };
  const key = (el, k) => el.dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true }));
  try {
    await wait(1200);
    location.hash = 'movimientos'; await wait(1200);
    const row = () => $$('tr.tx').find(r => r.textContent.includes('Netflix'));
    const amount = () => row().querySelector('td[id$="-amount"]');
    const before = amount().textContent.trim();
    say(amount().tabIndex === 0, 'the amount cell is reachable with Tab');
    amount().focus(); key(amount(), 'Enter');
    await ok(() => document.activeElement?.matches('td[id$="-amount"] input'), 'Enter on the cell opens the amount field with focus');
    key(document.activeElement, 'Escape');
    await ok(() => document.activeElement === amount() && !amount().querySelector('input'), 'Escape closes it and the focus returns to the cell');
    key(amount(), 'Enter'); await wait(200);
    const input = document.activeElement; input.value = '99.00'; key(input, 'Enter');
    await ok(() => amount().textContent.includes('99.00') && document.activeElement === amount(), `Enter saves the new amount (was ${before}) and keeps the focus`);
    const category = () => row().querySelector('td[id$="-category"]');
    // The category cell opens a native menu (captured in dev): "Sin categoría" plus every category; picking one saves it.
    const qa = window.__finanzas; qa.capture = true; qa.lastMenu = null;
    category().focus(); key(category(), 'Enter');
    await ok(() => qa.lastMenu?.length > 5, 'Enter on the category cell opens the category menu');
    qa.lastMenu.find(x => x && /Comida/.test(x[0]))[1]();
    await ok(() => row().querySelector('td[id$="-category"]').textContent.includes('Comida'), 'picking a category from the menu saves it');
    qa.lastMenu = null; category().dispatchEvent(new MouseEvent('dblclick', { bubbles: true }));
    await ok(() => qa.lastMenu?.length > 5, 'double click on the category cell opens the same menu');
  } catch (e) { say(false, 'error: ' + e); }
  window.__TAURI_INTERNALS__.invoke('qa_log', { line: 'DONE' });
})();
