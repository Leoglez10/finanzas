// What people ask their agent for, one widget per phrase: each has to draw what was asked and fit in its place.
(async () => {
  const inv = (c, a) => window.__TAURI_INTERNALS__.invoke(c, a);
  const wait = ms => inv('qa_sleep', { ms });
  const say = (ok, msg) => inv('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const until = async f => { for (let i = 0; i < 40; i++) { if (f()) return true; await wait(100); } return false; };
  const iso = d => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
  const today = new Date(), first = iso(new Date(today.getFullYear(), today.getMonth(), 1));
  const cut = root => [...root.querySelectorAll('*')].filter(n => {
    if (n.closest('.tip, .list, .spend:not(.stacked), .scroll, .months, svg, .text') || !n.getClientRects().length) return false;
    const b = root.getBoundingClientRect(), r = n.getBoundingClientRect();
    return r.bottom > b.bottom + 1 || r.right > b.right + 1 || r.top < b.top - 1;
  }).slice(0, 1).map(n => String(n.className || n.tagName));
  try {
    await wait(1200);
    const card = await inv('create_account', { name: 'Nu QA', offBudget: false, opening: -580000, date: first, card: { creditLimit: 2000000, cutDay: 25, dueDay: 5, annualRate: 9460, minPayment: 1668, lastFour: null } });
    await inv('save_installment', { id: null, draft: { accountId: card, name: 'Laptop', total: 1200000, months: 12, startDate: first, annualRate: 0 } });
    const debts = { source: 'debts', accounts: [card] };
    const asked = [
      ['Cuánto llevo usado de mi límite', { ...debts, component: 'ring', tint: '#820AD1', showLogo: true }, t => t.includes('de $20,000.00') && t.includes('Quedan $14,200.00')],
      ['Un velocímetro de gastos', { component: 'gauge', goal: 500000, period: 'thisMonth', color: 'green' }, t => t.includes('de $5,000.00')],
      ['Qué me queda de crédito', { ...debts, show: 'available', center: true, tint: '#820AD1' }, t => t.includes('14,200') && t.includes('Disponible')],
      ['Mi tarjeta en una barra', { ...debts, component: 'stack', showShare: true, tint: '#820AD1' }, t => t.includes('Disponible') && t.includes('29% usado')],
      ['Qué días gasto más', { component: 'heatmap', group: 'day', period: 'last90Days', color: 'red' }, (t, e) => e.querySelectorAll('.heat button').length === 90],
      ['Cómo voy acumulando', { component: 'line', group: 'day', period: 'thisMonth', running: true }, (t, e) => !!e.querySelector('.line')],
      ['A este ritmo', { measure: 'projected', period: 'thisMonth', caption: 'al cerrar el mes' }, t => t.includes('al cerrar el mes')],
      ['Qué subió', { component: 'bars', group: 'category', sort: 'change', period: 'thisMonth' }, t => /[+−]\$|Igual/.test(t)],
      ['Lo que debo a meses', { source: 'installments', component: 'progress' }, t => t.includes('Laptop') && t.includes('Ya pagado') && t.includes('de $12,000.00')],
      ['Cuánto me falta', { source: 'wishes', show: 'left', component: 'list' }, t => t.includes('Lo que falta')],
      ['Todo en color', { component: 'ring', goal: 500000, period: 'thisMonth', background: 'solid', color: 'violet', showShare: true }, t => /\d+%/.test(t)],
      ['Por grupo', { component: 'stack', group: 'categoryGroup', showShare: true, background: 'soft', color: 'blue' }, (t, e) => !!e.querySelector('.stack span')],
    ];
    const ids = [];
    for (const [title, spec] of asked) ids.push(await inv('save_widget', { id: null, spec: { title, ...spec }, restore: false }));
    location.hash = 'proximos'; await wait(300); location.hash = 'resumen';
    for (const [i, [title, , shows]] of asked.entries()) {
      const at = () => document.querySelector(`[data-widget="w${ids[i]}"] .own`);
      const drawn = await until(() => at() && !at().querySelector('[role=alert]') && shows(at().textContent.replace(/\s+/g, ' '), at()));
      const clipped = at() ? cut(at()) : ['missing'];
      say(drawn && !clipped.length, `"${title}"${drawn ? '' : ' shows ' + at()?.textContent.replace(/\s+/g, ' ').slice(0, 160)}${clipped.length ? ' clipped ' + clipped : ''}`);
    }
  } catch (e) { await say(false, String(e?.stack ?? e)); }
  await inv('qa_log', { line: 'DONE' });
})();
