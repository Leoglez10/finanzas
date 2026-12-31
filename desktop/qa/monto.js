// New movement: a long amount is never cut, and Enter turns "2050 - 300" into its result.
(async () => {
  const inv = (c, a) => window.__TAURI_INTERNALS__.invoke(c, a);
  const wait = ms => inv('qa_sleep', { ms }); // webview timers stop when the window is covered
  const say = (ok, msg) => inv('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const $ = s => document.querySelector(s);
  const ok = async (check, message) => { let pass = false; for (let i = 0; i < 60 && !(pass = !!(await check())); i++) await wait(100); say(pass, message()); };
  const input = () => $('dialog[open] input[aria-label="Monto"]');
  const type = async v => { input().value = v; input().dispatchEvent(new Event('input', { bubbles: true })); await wait(200); };
  const enter = async () => { const e = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }); input().dispatchEvent(e); await wait(200); return e.defaultPrevented; };
  const fits = () => { const box = $('dialog[open] .amount'); return input().scrollWidth <= input().clientWidth && box.scrollWidth <= box.clientWidth; };
  try {
    await wait(1200);
    location.hash = 'movimientos'; await wait(1200);
    [...document.querySelectorAll('.topbar .btn')].find(b => b.textContent.trim() === 'Gasto').click(); await wait(500);
    await ok(input, () => 'the dialog opens');
    for (const text of ['2222222', '222222222222', '1,250.50 + 2,300.75 + 89.90 - 1,000']) {
      await type(text);
      await ok(fits, () => `"${text}" is fully visible (${input().scrollWidth} in ${input().clientWidth}px, ${getComputedStyle(input()).fontSize})`);
    }
    await type('2050 - 293843');
    say(await enter() && input().value === '-291793.00', `Enter shows the result, even below zero (${input().value})`);
    $('dialog[open] button[value="save"]').click();
    await ok(() => $('dialog[open] .err')?.textContent.includes('mayor a cero'), () => 'a result below zero is not saved');
    await type('2050 - 300');
    say(await enter() && input().value === '1750.00' && !$('dialog[open] .err'), `Enter shows the result and clears the error (${input().value})`);
    say(!(await enter()), 'a second Enter is left to save');
    await type('100 * 3 + 0.37');
    $('dialog[open] button[value="save"]').click();
    await ok(() => !$('dialog[open]') && [...document.querySelectorAll('tr.tx')].some(r => r.textContent.includes('$300.37')), () => 'saving without Enter also uses the result');
  } catch (e) { say(false, 'exception: ' + e); }
  inv('qa_log', { line: 'DONE' });
})();
