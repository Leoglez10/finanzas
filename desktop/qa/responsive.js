// Narrow layouts: a long payment name never pushes the amount out of its card, and the brand stays clear of the macOS window buttons.
(async () => {
  const wait = ms => window.__TAURI_INTERNALS__.invoke('qa_sleep', { ms });
  const say = (ok, msg) => window.__TAURI_INTERNALS__.invoke('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const $ = s => document.querySelector(s);
  try {
    await wait(1500); location.hash = 'resumen'; await wait(1200);
    const card = [...document.querySelectorAll('.card')].find(c => c.querySelector('h2')?.textContent === 'Pagos por hacer');
    card.style.width = '308px';
    card.querySelector('.edit-name').textContent = 'Boleto NSQK, pagar a Mis papás antes de la fecha';
    await wait(300);
    const inner = card.getBoundingClientRect().right - 16;
    const right = Math.max(...[...card.querySelectorAll('.row .num')].map(n => n.getBoundingClientRect().right));
    say(right <= inner, `amounts stay inside a narrow card (${Math.round(right)}px of ${Math.round(inner)}px)`);

    const bar = $('.sidebar');
    const brandTop = () => Math.round($('.brand b').getBoundingClientRect().top - bar.getBoundingClientRect().top);
    const rest = brandTop();
    say(rest === 68, `the brand rests where it always did (${rest}px)`);
    bar.style.height = '420px'; bar.scrollTop = 200; await wait(300);
    say(bar.scrollTop > 100 && brandTop() >= 40, `scrolled ${bar.scrollTop}px, the brand stays below the window buttons (${brandTop()}px)`);
  } catch (e) { say(false, 'exception: ' + e); }
  window.__TAURI_INTERNALS__.invoke('qa_log', { line: 'DONE' });
})();
