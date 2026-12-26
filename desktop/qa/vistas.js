// Every view of every tab: the menu switches it, nothing spills sideways down to the narrowest window (900px, 648 without the sidebar), and the choice is remembered.
// With qa/shots.sh <dir> desktop/qa/vistas.js it also captures each view.
(async () => {
  const { invoke } = window.__TAURI_INTERNALS__;
  const wait = ms => invoke('qa_sleep', { ms });
  const log = line => invoke('qa_log', { line });
  const say = (ok, msg) => log((ok ? 'PASS ' : 'FAIL ') + msg);
  const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)];
  const until = async check => { for (let i = 0; i < 40; i++) { if (check()) return true; await wait(100); } return false; };
  const radios = () => $$('#view-pop input[type=radio]');
  // What sticks out of the page, or out of the card or tile that holds it.
  const spills = () => {
    const page = $('.page').getBoundingClientRect(), out = [];
    for (const el of $$('.page :is(.card, .kpis, .topbar, .btn, .num, .title, .chip, .input)')) {
      const r = el.getBoundingClientRect();
      if (!r.width || el.closest('dialog, [popover], .sr') || el.closest('.table-wrap')) continue;
      const box = el.parentElement?.closest('.row, .card, .budget-row')?.getBoundingClientRect() ?? page;
      if (r.right > Math.min(box.right, page.right) + 1 || r.left < box.left - 1) out.push(`${el.tagName}.${el.className} "${el.textContent.trim().slice(0, 24)}"`);
    }
    return out;
  };
  try {
    await wait(1500);
    for (const key of Object.keys(localStorage).filter(k => k.startsWith('finanzas.views.'))) localStorage.removeItem(key);
    location.hash = 'ajustes/deudas'; await wait(800);
    const sw = $$('label.setting').find(l => l.textContent.includes('Mostrar la página Deudas'))?.querySelector('input');
    if (sw && !sw.checked) { sw.click(); await wait(500); }
    // What the demo database lacks: long names, a card with terms, cajitas, a family and goals with a date.
    const iso = days => { const d = new Date(); d.setDate(d.getDate() + days); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`; };
    const [main] = await invoke('accounts_overview');
    const visa = await invoke('create_account', { name: 'Visa Oro', offBudget: true, opening: -1250000, date: iso(-20), card: { lastFour: '0042', creditLimit: 4000000, cutDay: 12, dueDay: 2, annualRate: 4500, minPayment: 500 } });
    await invoke('create_account', { name: 'Préstamo del coche', offBudget: true, opening: -8500000, date: iso(-20), card: null });
    await invoke('save_installment', { id: null, draft: { accountId: visa, name: 'Refrigerador de dos puertas con despachador', total: 1800000, months: 12, startDate: iso(-60), annualRate: 0 } });
    for (const [name, amount] of [['Ahorro', 90000], ['Vacaciones en la playa', 45000], ['Emergencias', 20000]]) {
      const to = await invoke('create_pocket', { parentId: main.id, name });
      await invoke('save_transfer', { id: null, from: main.id, to, amount, date: iso(-1), notes: 'Apartado', categoryId: null });
    }
    await invoke('save_wish', { id: null, draft: { name: 'Viaje a Oaxaca', price: 900000, url: '', notes: '', categoryId: null, kind: 'viaje', targetDate: iso(120), items: null } });
    const mom = await invoke('add_family_member', { name: 'Mamá' }), card = await invoke('add_family_card', { memberId: mom.id, alias: 'Tarjeta de mamá', lastFour: '7781' });
    const draft = (name, amount) => ({ name, amount, payment: { kind: 'external', cardId: card.id } });
    await invoke('add_family_charge', { memberId: mom.id, draft: { ...draft('Despensa de la quincena en el supermercado', 84550), date: iso(-1) } });
    await invoke('add_family_subscription', { memberId: mom.id, draft: { ...draft('Internet de la casa', 59900), start: iso(3), frequency: 'monthly', autoPost: false } });
    location.hash = 'resumen'; await wait(2500);
    say(!$('.view-btn'), 'Resumen keeps its own editor');

    for (const tab of ['movimientos', 'presupuesto', 'proximos', 'suscripciones', 'calendario', 'deseos', 'deudas', 'reportes', 'tarjetas', 'apartados', 'familia']) {
      location.hash = tab;
      if (!await until(() => $('.view-btn') && $('.page').children.length > 1)) { say(false, `${tab}: no Vista button`); continue; }
      await wait(700);
      const ids = radios().map(r => r.value);
      say(ids.length === 3 && radios()[0].checked, `${tab}: opens in its original view, of ${ids.join(', ')}`);
      for (const id of ids) {
        radios().find(r => r.value === id).click();
        await wait(350);
        const bad = [];
        for (const width of ['', '780px', '648px']) {
          $('.main').style.width = width; await wait(120);
          const out = spills();
          if (out.length) bad.push(`${width || 'full'}: ${out.slice(0, 3).join(', ')}`);
        }
        $('.main').style.width = '';
        say($('.page').dataset.view === id && !bad.length, `${tab}/${id} ${bad.join(' | ')}`);
        $('.main').scrollTop = 0; await wait(150);
        await log(`SHOT ${tab}-${id}`); await wait(1300);
      }
      radios()[0].click(); await wait(150);
    }

    location.hash = 'proximos'; await wait(700);
    $('.view-btn').click(); await wait(250);
    const pop = $('#view-pop').getBoundingClientRect();
    say($('#view-pop').matches(':popover-open') && pop.right <= innerWidth && pop.bottom <= innerHeight, 'the menu opens inside the window');
    radios()[1].click(); await wait(200);
    $$('#view-pop .seg button')[0].click();
    $('#view-pop .switch').click();
    $$('#view-pop .sections input')[0].click(); await wait(300);
    await log('SHOT menu'); await wait(1300);
    const page = $('.page').dataset;
    say(page.view === 'cuadros' && page.size === 's' && page.compact === 'true' && $('#view-pop .switch').checked && !$('.kpis').offsetParent, 'size, density and hidden sections apply at once');
    $('#view-pop').hidePopover();
    location.hash = 'suscripciones'; await wait(600);
    say($('.page').dataset.view === 'lista', 'another tab keeps its own view');
    location.hash = 'proximos'; await wait(600);
    say($('.page').dataset.view === 'cuadros' && JSON.parse(localStorage.getItem('finanzas.views.personal')).proximos.compact, 'coming back finds it as it was left');
    $$('#view-pop button').find(b => b.textContent.includes('Volver a la original')).click(); await wait(300);
    say($('.page').dataset.view === 'lista' && !!$('.kpis').offsetParent, 'and one click goes back to the original');

    location.hash = 'movimientos'; await wait(800);
    radios()[1].click(); await wait(400);
    $('tr.tx td.amt').dispatchEvent(new MouseEvent('dblclick', { bubbles: true })); await wait(300);
    say(!!$('tr.tx td.amt input'), 'amounts are still edited in place inside a tile');
    $('tr.tx td.amt input')?.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    radios()[0].click();
  } catch (e) { say(false, String(e?.stack ?? e)); }
  log('DONE');
})();
