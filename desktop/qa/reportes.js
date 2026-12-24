// Reportes: the net worth line reads day by day under the pointer and from the keyboard.
(async () => {
  const { invoke } = window.__TAURI_INTERNALS__;
  const wait = ms => invoke('qa_sleep', { ms });
  const say = (ok, msg) => invoke('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  try {
    await wait(1500);
    // The real mouse may be resting on the window.
    for (const type of ['pointermove', 'pointerdown', 'pointerout', 'pointerleave']) window.addEventListener(type, e => { if (e.isTrusted) e.stopImmediatePropagation(); }, true);
    location.hash = 'reportes'; await wait(1500);
    const plot = document.querySelector('.plot'), range = plot.querySelector('input'), box = plot.getBoundingClientRect();
    const tip = () => plot.querySelector('.readout');
    const move = part => plot.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, clientX: box.left + box.width * part }));
    say(!tip() && +range.max > 330 && document.querySelectorAll('.months span').length === 12, `a point per day (${range.max}) and twelve months under the line`);
    move(1); await wait(200);
    const today = String(new Date().getDate()), shown = document.querySelector('.card-h .num').textContent;
    say(tip()?.textContent.includes(shown) && tip().textContent.includes(` ${today} de `), `the right end is today: "${tip()?.textContent}"`);
    for (const part of [0, 0.49, 0.51, 1]) {
      move(part); await wait(100);
      const r = tip().getBoundingClientRect();
      say(r.left >= box.left && r.right <= box.right, `the reading stays inside the card at ${part * 100}%`);
    }
    plot.dispatchEvent(new PointerEvent('pointerleave')); await wait(100);
    say(!tip(), 'leaving the chart hides it');
    range.focus(); await wait(100);
    range.value = String(+range.max - 3); range.dispatchEvent(new Event('input', { bubbles: true })); await wait(100);
    say(!!tip() && range.getAttribute('aria-valuetext').includes(tip().querySelector('b').textContent), `the keyboard reads the same: "${range.getAttribute('aria-valuetext')}"`);
    range.blur(); await wait(100);
    const rows = [...document.querySelectorAll('.compare tbody tr')], band = () => plot.querySelector('.band');
    const quiet = rows.find(r => r.classList.contains('quiet')), latest = rows[0];
    say(!!quiet?.textContent.includes('Sin entradas ni salidas') && rows.length < 12, `quiet months share a line: "${quiet?.textContent.trim()}" (${rows.length} rows)`);
    const cents = t => Math.round(parseFloat(t.replace(/[^\d.-]/g, '')) * 100), cells = [...latest.querySelectorAll('td.num')].map(c => cents(c.textContent));
    say(cells[2] === cells[0] - cells[1], `"Te quedó" is what came in minus what went out: ${cells.slice(0, 3)}`);
    latest.dispatchEvent(new MouseEvent('mouseenter')); await wait(100);
    say(!!band() && Math.abs(band().getBoundingClientRect().right - box.right) < 2, 'pointing at the latest month lights up the end of the line');
    latest.dispatchEvent(new MouseEvent('mouseleave')); await wait(100);
    say(!band(), 'and leaving it turns it off');
    rows[1].querySelector('button').click(); await wait(800);
    say(/^#?\/?movimientos\?mes=\d{6}$/.test(location.hash), `a month opens its movements: ${location.hash}`);
    location.hash = 'reportes'; await wait(1200);
    say(!!document.querySelector('.compare'), 'back to Reportes');
    document.querySelectorAll('.compare tbody tr')[2].dispatchEvent(new MouseEvent('mouseenter')); await wait(300);
  } catch (e) { say(false, 'exception: ' + (e?.stack ?? e)); }
  invoke('qa_log', { line: 'DONE' });
})();
