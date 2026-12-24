// Every list: clicking a row only shows it; the pencil, or "Editar" inside, opens the form.
(async () => {
  const { invoke } = window.__TAURI_INTERNALS__;
  const wait = ms => invoke('qa_sleep', { ms });
  const say = (ok, msg) => invoke('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const $$ = s => [...document.querySelectorAll(s)], open = () => $$('dialog[open]');
  const close = async () => { open().forEach(d => d.close()); await wait(300); };
  const text = e => e?.textContent.replace(/\s+/g, ' ').trim();
  const find = (name, scope = '#main') => $$(`${scope} :is(.row, tr.tx)`).find(r => r.querySelector('.edit-name')?.textContent.trim() === name);
  try {
    await wait(1500);
    // The real mouse may be resting on the window.
    for (const type of ['pointerdown', 'mousedown', 'click', 'dblclick']) window.addEventListener(type, e => { if (e.isTrusted) { e.stopImmediatePropagation(); e.preventDefault(); } }, true);
    const today = await invoke('today'), accounts = await invoke('accounts_overview');
    const bank = accounts.find(a => a.name === 'Cuenta principal').id, card = accounts.find(a => a.name === 'Tarjeta').id;
    const mom = await invoke('add_family_member', { name: 'Mama' });
    const cash = await invoke('add_family_cash', { memberId: mom.id, alias: 'Cartera Mamá' });
    await invoke('add_family_subscription', { memberId: mom.id, draft: { name: 'QA Gym', amount: 110000, payment: { kind: 'external', cardId: cash.id }, start: today, frequency: 'monthly', autoPost: false } });
    await invoke('add_family_charge', { memberId: mom.id, draft: { date: today, name: 'QA Súper', amount: 30000, payment: { kind: 'personal', accountId: bank } } });
    await invoke('set_card_terms', { accountId: card, terms: { creditLimit: 1000000, cutDay: 12, dueDay: 2, annualRate: 4550, minPayment: 500 } });
    await invoke('save_installment', { id: null, draft: { accountId: card, name: 'QA Tele', total: 1200000, months: 12, startDate: today, annualRate: 0 } });
    await wait(1500); // the app polls the data version

    location.hash = 'ajustes'; await wait(1200);
    for (const t of $$('#main .subnav .nav').map((_, i) => i)) { $$('#main .subnav .nav')[t].click(); await wait(400); if (text(document.querySelector('#main')).includes('Mostrar la página Deudas')) break; }
    const debts = $$('#main .setting').find(l => text(l).includes('Mostrar la página Deudas'))?.querySelector('input');
    if (debts && !debts.checked) { debts.click(); await wait(800); }
    const check = async (where, route, name, shows, form = d => !!d?.querySelector('input')) => {
      location.hash = route; await wait(1500);
      const row = () => find(name);
      if (!row()) return say(false, `${where}: no row "${name}"`);
      row().click(); await wait(700);
      const d = open()[0];
      say(open().length === 1 && d.classList.contains('detail') && !d.querySelector('input') && shows.every(t => text(d).includes(t)), `${where}: the row shows it: "${text(d)}"`);
      [...(d?.querySelectorAll('button') ?? [])].find(b => text(b) === 'Editar')?.click(); await wait(800);
      say(!document.querySelector('dialog.detail[open]') && form(open()[0]), `${where}: "Editar" opens the form`);
      await close();
      if (route === 'resumen') return; // no room for a pencil there
      if (route.startsWith('familia')) { location.hash = 'resumen'; await wait(500); location.hash = route; await wait(1500); }
      row().querySelector('button[aria-label^="Editar"]').click(); await wait(800);
      say(!document.querySelector('dialog.detail[open]') && form(open()[0]), `${where}: so does the pencil`);
      await close();
    };
    await check('Próximos', 'proximos', 'Renta', ['Venció hace', 'Cada mes', 'Cuenta principal', 'Registrar']);
    await check('Movimientos', 'movimientos', 'Netflix', ['Sale de', 'Categoría']);
    await check('Resumen, pagos', 'resumen', 'Renta', ['Venció hace', 'Cada mes']);
    await check('Deudas', 'deudas', 'QA Tele', ['Pagas al mes', '$1,000.00', 'Sin intereses']);
    await check('Familia, suscripciones', `familia?familiar=${mom.id}`, 'QA Gym', ['Se cobra hoy', 'Cartera Mamá', 'Registrar cobro']);
    await check('Familia, gastos', `familia?familiar=${mom.id}`, 'QA Súper', ['Te lo debe', 'Cuenta principal', 'Me lo pagó'], () => !!document.querySelector('#main .editor input'));

    location.hash = 'resumen'; await wait(1200);
    const recent = $$('#main .card').find(c => text(c.querySelector('h2')) === 'Últimos movimientos')?.querySelector('.row');
    recent?.click(); await wait(600);
    say(!!document.querySelector('dialog.detail[open]')?.textContent.includes('Fecha'), 'Resumen, últimos movimientos: the row shows it');
    await close();

    location.hash = 'movimientos'; await wait(1200);
    const cell = find('Netflix').querySelector('td.amt');
    cell.click(); await wait(400); const quiet = !open().length;
    cell.dispatchEvent(new MouseEvent('dblclick', { bubbles: true })); await wait(400);
    say(quiet && !!cell.querySelector('input'), 'Movimientos: double click on the amount still edits it in place');
    location.hash = 'proximos'; await wait(1200);
    find('Renta').querySelector('.meta .text-link').click(); await wait(600);
    say(location.hash.startsWith('#cuenta-') && !open().length, 'a link inside a row still goes where it says');
    location.hash = 'proximos'; await wait(1200);
    find('Renta').click(); await wait(600);
    document.getAnimations().forEach(a => { try { a.finish(); } catch { /* endless ones cannot finish */ } });
  } catch (e) { say(false, 'exception: ' + (e?.stack ?? e)); }
  invoke('qa_log', { line: 'DONE' });
})();
