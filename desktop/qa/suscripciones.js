// Suscripciones: who pays, what is late, paying it from here (and undoing it), and opening any row.
(async () => {
  const { invoke } = window.__TAURI_INTERNALS__;
  const wait = ms => invoke('qa_sleep', { ms });
  const say = (ok, msg) => invoke('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const iso = d => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
  const ago = n => { const d = new Date(); d.setDate(d.getDate() - n); return iso(d); };
  const row = name => [...document.querySelectorAll('.list .row')].find(r => r.querySelector('.title button')?.textContent === name);
  const card = title => [...document.querySelectorAll('section.card')].find(c => c.querySelector('h2')?.textContent === title);
  try {
    await wait(1500);
    // The real mouse may be resting on the window.
    for (const type of ['pointerdown', 'mousedown', 'click']) window.addEventListener(type, e => { if (e.isTrusted) { e.stopImmediatePropagation(); e.preventDefault(); } }, true);
    const mom = await invoke('add_family_member', { name: 'Mama' });
    const cash = await invoke('add_family_cash', { memberId: mom.id, alias: 'Cartera Mamá' });
    const add = (name, amount, start) => invoke('add_family_subscription', { memberId: mom.id, draft: { name, amount, payment: { kind: 'external', cardId: cash.id }, start, frequency: 'monthly', autoPost: false } });
    await add('Amazon HBO', 39900, ago(13)); await add('Gym', 110000, ago(-20));
    location.hash = 'suscripciones'; await wait(2500);
    const theirs = card('Las paga tu familia');
    say(!!card('Las pagas tú')?.contains(row('Netflix')) && theirs?.contains(row('Gym')) && theirs.querySelector('.total').textContent.includes('1,499.00'), 'yours and your family\'s are apart, with a subtotal');
    say(row('Amazon HBO')?.textContent.includes('Venció hace 13 días') && theirs.querySelector('.row') === row('Amazon HBO'), `the late one says so and goes first: "${row('Amazon HBO')?.textContent.trim()}"`);
    say(row('Gym').textContent.includes('en 20 días') && !row('Gym').textContent.includes('Ya se pagó'), `the others say how long is left: "${row('Gym').textContent.trim()}"`);
    say([...document.querySelectorAll('.kpi')].some(k => k.textContent.includes('Tu próximo cobro')), 'the strip shows your next charge');
    const charges = async () => (await invoke('family_details', { memberId: mom.id })).charges.length;
    [...row('Amazon HBO').querySelectorAll('button')].find(b => b.textContent.includes('Ya se pagó')).click(); await wait(1500);
    say(await charges() === 1 && !row('Amazon HBO').textContent.includes('Venció') && !document.querySelector('dialog[open]'), '"Ya se pagó" records it, moves the date and opens nothing');
    [...document.querySelectorAll('button')].find(b => b.textContent.trim() === 'Deshacer').click(); await wait(1500);
    say(await charges() === 0 && row('Amazon HBO').textContent.includes('Venció hace 13 días'), 'undo puts it back');
    row('Amazon HBO').click(); await wait(700);
    let d = document.querySelector('dialog[open]');
    say(d?.classList.contains('detail') && !d.querySelector('input') && ['$399', 'Venció hace 13 días', 'Cartera Mamá', 'Cada mes', '4,788.00'].every(t => d.textContent.includes(t)), `clicking a row only shows it: "${d?.textContent.replace(/\s+/g, ' ').trim()}"`);
    [...d.querySelectorAll('button')].find(b => b.textContent.trim() === 'Editar').click(); await wait(700);
    d = document.querySelector('dialog[open]');
    say(document.querySelectorAll('dialog[open]').length === 1 && [...d.querySelectorAll('input')].some(i => i.value === 'Amazon HBO'), 'its Editar button swaps it for the form');
    d.close(); await wait(400);
    row('Netflix').querySelector('[aria-label="Editar Netflix"]').click(); await wait(700);
    d = document.querySelector('dialog[open]');
    say(!d?.classList.contains('detail') && [...(d?.querySelectorAll('input') ?? [])].some(i => i.value === 'Netflix'), 'the pencil on a row goes straight to the form');
    d?.close(); await wait(400);
    row('Netflix').querySelector('.title button').click(); await wait(700);
    say(!!document.querySelector('dialog.detail[open]')?.textContent.includes('Netflix'), 'the name shows it too, from the keyboard');
    document.querySelector('dialog[open]')?.close(); await wait(4500);
    row('Amazon HBO').click(); await wait(500);
    // A covered window pauses the opening animation on its first, transparent frame.
    document.querySelector('dialog[open]').getAnimations().forEach(a => a.finish()); await wait(300);
    const at = document.querySelector('dialog[open]').getBoundingClientRect();
    say(at.width > 300 && at.top >= 0 && at.bottom <= innerHeight && getComputedStyle(document.querySelector('dialog[open]')).opacity === '1', `it is on screen: ${Math.round(at.width)}x${Math.round(at.height)}`);
  } catch (e) { say(false, 'exception: ' + (e?.stack ?? e)); }
  invoke('qa_log', { line: 'DONE' });
})();
