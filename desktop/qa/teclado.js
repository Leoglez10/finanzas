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
    // The category cell opens the app's own list; picking saves, "+" on a group creates a category there and picks it.
    const pop = () => document.querySelector('.cat-pop:popover-open');
    const opts = () => [...pop().querySelectorAll('.opt')];
    const opt = name => opts().find(o => o.textContent.trim() === name);
    category().focus(); key(category(), 'Enter');
    await ok(() => pop() && opts().length > 5 && document.activeElement.matches('.cat-pop .opt[aria-pressed="true"]'), 'Enter on the category cell opens the list on the current category');
    const from = opts().indexOf(document.activeElement);
    key(document.activeElement, 'ArrowDown');
    await ok(() => opts().indexOf(document.activeElement) === (from + 1) % opts().length, 'arrow down moves to the next category');
    opt('Transporte').click();
    await ok(() => !pop() && category().textContent.includes('Transporte'), 'picking a category saves it and closes the list');
    category().dispatchEvent(new MouseEvent('dblclick', { bubbles: true }));
    await ok(() => pop(), 'double click on the category cell opens the same list');
    pop().querySelector('.group .btn').click();
    await ok(() => document.activeElement.matches('.cat-pop .new input'), '"+" on a group asks for the name');
    const fresh = document.activeElement; fresh.value = 'Mascotas'; fresh.dispatchEvent(new Event('input', { bubbles: true }));
    await wait(100); fresh.form.requestSubmit();
    await ok(() => !pop() && category().textContent.includes('Mascotas'), 'the new category is created and saved on the movement');
    category().dispatchEvent(new MouseEvent('dblclick', { bubbles: true }));
    await ok(() => pop() && opt('Mascotas')?.getAttribute('aria-pressed') === 'true', 'the new category shows in the list, selected');
    pop().hidePopover();
  } catch (e) { say(false, 'error: ' + e); }
  window.__TAURI_INTERNALS__.invoke('qa_log', { line: 'DONE' });
})();
