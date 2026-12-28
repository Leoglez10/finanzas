// Presupuesto: suggestions for the month (change one, leave one out, apply, undo), unused categories folded, and paying a card from what was set aside.
(async () => {
  const wait = ms => window.__TAURI_INTERNALS__.invoke('qa_sleep', { ms }); // webview timers stop when the window is covered
  const inv = (c, a) => window.__TAURI_INTERNALS__.invoke(c, a);
  const say = (ok, msg) => inv('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const $ = s => document.querySelector(s);
  const ok = async (check, message) => { let pass = false; for (let i = 0; i < 60 && !(pass = !!(await check())); i++) await wait(100); say(pass, message()); };
  const set = (el, v, type = 'input') => { el.value = v; el.dispatchEvent(new Event(type, { bubbles: true })); };
  const cents = el => Math.round(Number(el.textContent.replace(/[^\d.-]/g, '')) * 100);
  const button = (root, text) => [...document.querySelectorAll(root + ' button')].find(b => b.textContent.includes(text));
  const amount = name => $(`.suggestions input[aria-label="Apartar para ${name}"]`);
  const today = new Date(), iso = d => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
  try {
    await wait(1200);
    // A card off the budget with a purchase, and categories for its payment and for nothing.
    const group = (await inv('categories_grouped')).find(g => !g.isIncome);
    const debts = await inv('create_category', { groupId: group.id, name: 'Deudas' });
    await inv('create_category', { groupId: group.id, name: 'QA Sin uso' });
    await inv('create_account', { name: 'QA Visa', offBudget: true, opening: -123400, date: iso(today), card: {} });
    location.hash = 'movimientos'; await wait(400); location.hash = 'presupuesto'; await wait(1200);
    await ok(() => amount('Deudas')?.value === '1234.00', () => `the debt is suggested: ${amount('Deudas')?.value}`);
    await ok(() => $('.hero').textContent.includes('Libre de verdad') || $('.hero').textContent.includes('Te falta'), () => 'the header says what is really free');
    const figures = () => [...document.querySelectorAll('.hero .legend b')].map(cents);
    const free = () => cents($('.hero .money')) * ($('.hero').textContent.includes('Te falta') ? -1 : 1);
    await ok(() => { const [cash, held, apart] = figures(); return apart > 0 && cash - held - apart === free(); }, () => `have ${figures()[0]} = in categories ${figures()[1]} + to set aside ${figures()[2]} + free ${free()}`);
    await ok(() => !$('[role=group][aria-label="QA Sin uso"]') && button('.budget', 'sin uso'), () => 'an unused category is folded');
    button('.budget', 'sin uso').click(); await wait(300);
    await ok(() => $('[role=group][aria-label="QA Sin uso"]'), () => 'and shows on request');

    set(amount('Deudas'), 'x'); await wait(200);
    await ok(() => button('.suggestions', 'Aplicar').disabled, () => 'a wrong amount cannot be applied');
    for (const box of document.querySelectorAll('.suggestions input[type=checkbox]')) if (box.getAttribute('aria-label') !== 'Incluir Deudas' && box.checked) box.click();
    set(amount('Deudas'), '1,000'); await wait(300);
    await ok(() => button('.suggestions', 'Aplicar $1,000.00'), () => `only the chosen ones add up: "${button('.suggestions', 'Aplicar')?.textContent.trim()}"`);
    const before = free();
    button('.suggestions', 'Aplicar').click();
    const assigned = () => $('input[aria-label="Asignado a Deudas"]')?.value;
    await ok(() => assigned() === '1000.00' && amount('Deudas')?.value === '234.00', () => `applied: ${assigned()}, still suggested ${amount('Deudas')?.value}`);
    await ok(() => free() === before, () => 'setting it aside does not change what is free');
    $('.toast.show button').click();
    await ok(() => amount('Deudas')?.value === '1234.00' && assigned() !== '1000.00', () => 'undo takes it back');

    button('.sidebar', 'Agregar').click(); await wait(400);
    location.hash = 'movimientos'; await wait(600);
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })); await wait(200);
    button('#main', 'Transferir').click(); await wait(500);
    const selects = () => [...document.querySelectorAll('dialog[open] select')];
    const to = selects()[1], visa = [...to.options].find(o => o.textContent.includes('QA Visa'));
    to.value = visa.value; to.dispatchEvent(new Event('change', { bubbles: true }));
    await ok(() => selects()[2]?.selectedOptions[0]?.textContent === 'Deudas', () => `paying a card picks the category of debts (${selects()[2]?.selectedOptions[0]?.textContent})`);
    const other = [...to.options].find(o => o !== visa); to.value = other.value; to.dispatchEvent(new Event('change', { bubbles: true }));
    await ok(() => !selects()[2], () => 'and not between accounts of the budget');
    $('dialog[open]').close(); await wait(300);
    location.hash = 'presupuesto'; await wait(1000); scrollTo(0, 0);
    say(debts > 0, 'end');
  } catch (e) { say(false, 'exception: ' + e); }
  inv('qa_log', { line: 'DONE' });
})();
