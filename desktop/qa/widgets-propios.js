// Widgets of the user's own: every source drawn by every component, made, changed, duplicated, deleted and brought back.
(async () => {
  const inv = (c, a) => window.__TAURI_INTERNALS__.invoke(c, a);
  const wait = ms => inv('qa_sleep', { ms });
  const say = (ok, msg) => inv('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const shot = async n => { if (window.QA_SHOTS) { await inv('qa_log', { line: 'SHOT ' + n }); await wait(2500); } };
  const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)];
  const until = async f => { for (let i = 0; i < 40; i++) { if (f()) return true; await wait(100); } return false; };
  const button = (text, root = document) => [...root.querySelectorAll('button')].find(b => b.textContent.trim() === text);
  const w = id => $(`[data-widget="${id}"]`);
  const titled = t => $$('[data-widget] .own').find(e => e.querySelector('h2')?.textContent === t);
  const type = (el, v) => { el.value = v; el.dispatchEvent(new Event('input', { bubbles: true })); el.dispatchEvent(new Event('change', { bubbles: true })); };
  const now = new Date(), iso = d => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
  const span = { start: iso(new Date(now.getFullYear(), now.getMonth(), 1)), end: iso(new Date(now.getFullYear(), now.getMonth() + 1, 0)) };
  const cut = root => [...root.querySelectorAll('*')].filter(n => {
    if (n.closest('.tip, .list, .spend, .scroll, .months, svg, .text') || !n.getClientRects().length) return false;
    const b = root.getBoundingClientRect(), r = n.getBoundingClientRect();
    return r.bottom > b.bottom + 1 || r.right > b.right + 1 || r.top < b.top - 1;
  }).slice(0, 1).map(n => String(n.className || n.tagName));
  try {
    await wait(1500);
    // The arrangement of 0.19 and earlier lived in localStorage.
    const { profile } = await inv('dashboard', span), key = `finanzas.dashboard.${profile}`;
    await inv('save_dashboard_layout', { layout: 'null' });
    localStorage.setItem(key, JSON.stringify([{ id: 'recientes', hidden: false, span: 6 }, { id: 'hero', hidden: true, span: 4 }]));
    location.hash = 'proximos'; await wait(300); location.hash = 'resumen';
    say(await until(() => w('recientes')?.style.gridArea.startsWith('1 / 1') && !w('hero')), 'takes the old arrangement over');
    say(await until(() => localStorage.getItem(key) === null) && (await inv('dashboard', span)).layout.includes('recientes'), 'and keeps it in the database from then on');

    // One an agent changed before the app was opened: both survive.
    localStorage.setItem(key, JSON.stringify([{ id: 'recientes', hidden: false, span: 6 }, { id: 'hero', hidden: true, span: 4 }]));
    await inv('save_dashboard_layout', { layout: JSON.stringify({ list: [{ id: 'cuentas', hidden: false, w: 2, h: 2, moved: true }], narrow: null }) });
    location.hash = 'proximos'; await wait(300); location.hash = 'resumen';
    say(await until(() => w('cuentas')?.style.gridArea === '1 / 1 / span 2 / span 2' && w('recientes')?.style.gridArea.includes('span 6') && !w('hero')), 'keeps the old arrangement and what an agent asked for');
    await until(() => localStorage.getItem(key) === null);
    say(await inv('save_dashboard_layout', { layout: '[]', profile: 'otro' }) === false && (await inv('dashboard', span)).layout.includes('recientes'), 'an arrangement meant for another profile is not saved');

    // A debt someone helps with: your part is the number, and under it who pays the rest.
    const card = await inv('create_account', { name: 'Nu QA', offBudget: false, opening: -580000, date: span.start, card: null });
    const helper = await inv('add_family_member', { name: 'QA Mamá' });
    await inv('set_help', { of: { kind: 'account', id: card }, memberId: helper.id, amount: 150000 });
    const owed = await inv('save_widget', { id: null, spec: { title: 'Lo que debo en Nu', source: 'debts', component: 'figure', accounts: [card], icon: 'card', color: 'violet', background: 'soft', width: 3, height: 2 }, restore: false });
    location.hash = 'proximos'; await wait(300); location.hash = 'resumen';
    say(await until(() => { const t = titled('Lo que debo en Nu')?.textContent.replace(/\s/g, '') ?? ''; return t.includes('4,300') && t.includes('QAMamápaga$1,500.00de$5,800.00'); }), 'a shared debt shows your part and who pays the rest');
    say(!cut(titled('Lo que debo en Nu')).length, 'and it fits');
    await inv('set_card_terms', { accountId: card, terms: { creditLimit: 2000000, cutDay: 25, dueDay: 5, annualRate: null, minPayment: null, lastFour: null } });
    await inv('save_widget', { id: owed, spec: { title: 'Mi tarjeta Nu', source: 'debts', component: 'donut', accounts: [card], icon: 'card', color: 'violet', background: 'soft', showShare: true, width: 3, height: 2 }, restore: false });
    location.hash = 'proximos'; await wait(300); location.hash = 'resumen';
    say(await until(() => { const t = titled('Mi tarjeta Nu')?.textContent.replace(/\s/g, '') ?? ''; return ['Tú', 'QAMamá', 'Disponible', '14,200', 'debestú', '29%usado'].every(x => t.includes(x)); }), 'a donut of one card splits its limit');
    say(!cut(titled('Mi tarjeta Nu')).length, 'and it fits too');
        await inv('delete_widget', { id: owed });

    // A widget of a deleted account can still be changed.
    const account = await inv('create_account', { name: 'Temporal', offBudget: false, opening: null, date: span.start, card: null });
    const orphan = await inv('save_widget', { id: null, spec: { title: 'Huérfano', source: 'accounts', component: 'list', accounts: [account] }, restore: false });
    await inv('delete_account', { id: account }); await until(() => w(`w${orphan}`));
    button('Personalizar').click(); await wait(300); w(`w${orphan}`).querySelector('.change').click(); await wait(600);
    const gone = $$('dialog.widget .pick').find(l => l.textContent.trim() === 'Cuenta eliminada');
    say(gone && !button('Guardar', $('dialog.widget')).disabled, 'a widget of a deleted account can be saved');
    gone.querySelector('input').click(); await wait(400); button('Guardar', $('dialog.widget')).click();
    say(await until(() => w(`w${orphan}`)?.querySelectorAll('.row').length > 0), 'and unticking it shows every account again');
    button('Listo').click(); await inv('delete_widget', { id: orphan }); await until(() => !w(`w${orphan}`));

    // What an agent saves shows up by itself, and its notice leads to it.
    const base = { title: 'Del agente', component: 'columns', group: 'month', period: 'last6Months' };
    const agent = await inv('save_widget', { id: null, spec: base, restore: false });
    say(await until(() => w(`w${agent}`)?.querySelectorAll('.col').length === 6), 'an agent\'s widget appears without reloading');
    $('.main').scrollTop = 0; location.hash = `resumen?widget=${agent}`; await wait(1200);
    const at = w(`w${agent}`).getBoundingClientRect();
    say(at.top >= 0 && at.bottom <= innerHeight + 1 && location.hash === '#resumen', `its link scrolls to it (${at.top | 0}-${at.bottom | 0})`);
    await inv('delete_widget', { id: agent }); await until(() => !w(`w${agent}`));

    // Every source with every component, in the smallest size it allows and its default one.
    button('Personalizar').click(); await wait(300);
    button('Crear widget').click(); await wait(500);
    const dialog = $('dialog.widget'), source = () => [...dialog.querySelectorAll('label.field')].find(l => l.textContent.startsWith('Datos')).querySelector('select');
    const bad = []; let drawn = 0;
    for (const s of [...source().options].map(o => o.value)) {
      type(source(), s); await wait(250);
      const names = [...dialog.querySelectorAll('.seg.wrap button')].map(b => b.textContent);
      for (const name of names.length ? names : ['Texto']) {
        if (names.length) button(name, dialog.querySelector('.seg.wrap')).click();
        await wait(320);
        const view = dialog.querySelector('.preview .own'), clipped = cut(view);
        drawn++;
        if (view.querySelector('[role=alert]') && s !== 'note') bad.push(`${s}/${name}: ${view.querySelector('[role=alert]').textContent}`);
        else if (clipped.length) bad.push(`${s}/${name} clipped ${clipped}`);
        if (['movements', 'budget'].includes(s)) await shot(`${s}-${name}`);
      }
    }
    say(!bad.length && drawn > 50, `${drawn} combinations draw ${bad.slice(0, 6)}`);

    // Made from a starting point.
    button('Dónde compro', dialog).click(); await wait(300);
    type($('#widget-name'), ''); button('Crear widget', dialog).click(); await wait(200);
    say(dialog.open && $('#widget-name-error') && document.activeElement.id === 'widget-name', 'asks for a title');
    type($('#widget-name'), 'Mis tiendas');
    dialog.querySelector('input[name=widget-color][value=violet]').click(); button('Suave', dialog).click(); await wait(300);
    await shot('editor');
    button('Crear widget', dialog).click();
    say(await until(() => titled('Mis tiendas')) && !dialog.open, 'the new widget is on Resumen');
    const mine = titled('Mis tiendas').closest('[data-widget]').dataset.widget;
    say(titled('Mis tiendas').querySelectorAll('.bar').length > 2 && titled('Mis tiendas').classList.contains('soft'), 'with its bars and its background');

    // Changed, duplicated, deleted and brought back.
    await wait(1700);
    const edit = async id => { w(id).querySelector('.change').click(); await wait(500); };
    await edit(mine);
    type($('#widget-name'), 'Tiendas'); button('Color', dialog).click(); button('Dona', dialog.querySelector('.seg.wrap')).click(); await wait(300);
    button('Guardar', dialog).click();
    say(await until(() => titled('Tiendas')?.querySelector('.donut') && titled('Tiendas').classList.contains('solid')), 'saves the changes');
    await edit(mine); button('Duplicar', dialog).click(); await wait(100); button('Crear widget', dialog).click();
    say(await until(() => titled('Tiendas (copia)') && titled('Tiendas')), 'duplicates it');
    const place = w(mine).style.gridArea;
    await wait(1700); await edit(mine); button('Eliminar', dialog).click();
    say(await until(() => !w(mine)) && !dialog.open, 'deletes it');
    button('Deshacer').click();
    say(await until(() => w(mine)) && w(mine).style.gridArea === place, `undo brings it back to its place (${place})`);

    // It moves and resizes like the rest, and stays so.
    w(mine).querySelectorAll('.sizes button')[3].click(); await wait(400);
    say(w(mine).style.gridArea.includes('span 6'), 'resizes like the others');
    button('Listo').click(); location.hash = 'proximos'; await wait(300); location.hash = 'resumen';
    say(await until(() => w(mine)?.style.gridArea.includes('span 6')), 'and the size is kept');

    // Every component at every size on the grid.
    const specs = [['figure', {}], ['figure', { compare: true, goal: 100000, icon: 'cash', background: 'solid', color: 'green' }], ['list', { source: 'upcoming' }], ['list', { kind: 'net', period: 'last3Months' }], ['table', { group: 'category', showShare: true }],
      ['bars', { group: 'category', showShare: true }], ['columns', { group: 'month', period: 'last12Months', goal: 200000 }], ['columns', { group: 'weekday', measure: 'average' }], ['line', { source: 'netWorth', period: 'last6Months' }], ['line', { group: 'week', period: 'last3Months', background: 'solid', color: 'blue' }],
      ['donut', { group: 'category', limit: 3, showShare: true, color: 'violet' }], ['progress', { goal: 400000 }], ['progress', { source: 'budget' }], ['progress', { source: 'wishes', background: 'soft', color: 'amber' }], ['text', { source: 'note', note: 'Pagar la tenencia\nantes de marzo', background: 'solid', color: 'pink' }]];
    const made = [];
    for (const [component, more] of specs) made.push('w' + await inv('save_widget', { id: null, spec: { title: `${component} ${made.length}`, component, ...more }, restore: false }));
    await inv('save_dashboard_layout', { layout: JSON.stringify([...made.map(id => ({ id, hidden: false })), ...['hero', 'pagos', 'kpis', 'gasto', 'chart', 'presupuesto', 'recientes', 'cuentas', 'deseos'].map(id => ({ id, hidden: true }))]) });
    location.hash = 'proximos'; await wait(300); location.hash = 'resumen'; await until(() => w(made.at(-1))); await wait(400);
    $('.main').scrollTop = 0; await shot('todos1'); $('.main').scrollTop = 700; await wait(200); await shot('todos2'); $('.main').scrollTop = 1400; await wait(200); await shot('todos3');
    const clips = () => made.flatMap(id => cut(w(id).querySelector('.own')).map(c => `${w(id).querySelector('h2').textContent}:${c}`));
    say(!clips().length, `default sizes fit ${clips()}`);
    button('Personalizar').click(); await wait(300);
    for (const i of [0, 1, 2, 3]) {
      for (const id of made) w(id).querySelectorAll('.sizes button')[i].click();
      await wait(500); const c = clips(); say(!c.length, `size ${'SMLX'[i]} fits ${c}`);
      if (i === 0) { $('.main').scrollTop = 0; await wait(200); await shot('chicos'); }
    }
    button('Listo').click();
  } catch (e) { say(false, 'threw ' + e + ' ' + (e.stack || '')); }
  inv('qa_log', { line: 'DONE' });
})();
