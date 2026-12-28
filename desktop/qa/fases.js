// Transfers, account editing, loans, investments, the add menu, family paybacks and the three new screens.
(async () => {
  const inv = (c, a) => window.__TAURI_INTERNALS__.invoke(c, a);
  const wait = ms => inv('qa_sleep', { ms }); // webview timers stop when the window is covered
  const say = (ok, msg) => inv('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const $ = s => document.querySelector(s);
  const $$ = s => [...document.querySelectorAll(s)];
  const ok = async (check, message) => { let pass = false; for (let i = 0; i < 40 && !(pass = !!(await check())); i++) await wait(100); say(pass, message); };
  const set = (el, v) => { el.value = v; el.dispatchEvent(new Event('input', { bubbles: true })); el.dispatchEvent(new Event('change', { bubbles: true })); };
  const button = (text, scope = '#main') => $$(`${scope} button`).find(b => b.textContent.trim().includes(text));
  const main = () => $('#main').textContent;
  const open = async route => { location.hash = route; await wait(1200); };
  const noError = name => say(!$('#main .err'), `${name} shows no error ${$('#main .err')?.textContent ?? ''}`);
  const balance = async id => (await inv('accounts_overview')).find(a => a.id === id).balance;
  const today = () => inv('today');
  const field = (scope, label) => [...scope.querySelectorAll('label')].find(l => l.textContent.includes(label))?.querySelector('input, select');
  try {
    await wait(1500);
    const day = await today();
    const accounts = await inv('accounts_overview');
    const bank = accounts.find(a => a.name === 'Cuenta principal').id, card = accounts.find(a => a.name === 'Tarjeta').id;

    // Transfer through the dialog.
    const before = [await balance(bank), await balance(card)];
    await open('movimientos');
    button('Transferir').click(); await wait(500);
    let d = $('dialog[open]');
    set(d.querySelector('input[aria-label="Monto"]'), '100');
    set(field(d, 'Desde'), String(bank)); await wait(200);
    set(field(d, 'Hacia'), String(card));
    d.querySelector('button[value="save"]').click();
    await ok(async () => await balance(bank) === before[0] - 10000 && await balance(card) === before[1] + 10000, 'a transfer moves 100 between the two accounts');
    await ok(() => main().includes('Transferencia'), 'Movimientos labels it as a transfer');

    // Account editing.
    await open(`cuenta-${bank}`);
    say(!!button('Apariencia'), 'the account keeps its Apariencia button');
    button('Editar cuenta').click(); await wait(500);
    d = $('dialog[open]');
    set(d.querySelector('label.field > input.input'), 'QA Banco');
    d.querySelector('button[value="save"]').click();
    await ok(() => $$('.sidebar .nav').some(n => n.textContent.includes('QA Banco')), 'renaming shows in the sidebar');

    // Loan.
    const loan = await inv('create_account', { name: 'QA Auto', offBudget: false, opening: null, date: day, card: null });
    await inv('set_account_style', { accountId: loan, icon: 'house', color: null });
    await wait(1500);
    await open(`cuenta-${loan}`);
    button('Agregar datos').click(); await wait(300);
    const form = $('#main form');
    set(field(form, 'Monto original'), '120000');
    set(field(form, 'Tasa anual'), '12');
    set(field(form, 'Mensualidad'), '5000');
    form.requestSubmit();
    await ok(() => main().includes('Terminas') && main().includes('$120,000.00'), 'the loan shows what is paid and when it ends');
    set(field($('#main'), 'Si abonas de más'), '1000');
    await ok(() => main().includes('meses antes'), 'paying extra shows the months saved');
    noError('the loan page');

    // Investment.
    const fund = await inv('create_account', { name: 'QA Cetes', offBudget: true, opening: 1000000, date: day, card: null });
    await inv('set_account_style', { accountId: fund, icon: 'chart', color: null });
    await wait(1500);
    await open(`cuenta-${fund}`);
    set(field($('#main'), '¿Cuánto vale?'), '10500');
    button('Registrar valor').closest('form').requestSubmit();
    await ok(() => main().includes('Ganancia') && main().includes('$500.00'), 'the investment shows its gain');
    noError('the investment page');

    // A transfer out of the budget can be counted against a category.
    const category = (await inv('categories_grouped')).find(g => !g.isIncome).categories[0];
    await open('movimientos');
    button('Transferir').click(); await wait(500);
    d = $('dialog[open]');
    set(d.querySelector('input[aria-label="Monto"]'), '75');
    set(field(d, 'Desde'), String(bank)); await wait(200);
    set(field(d, 'Hacia'), String(fund)); await wait(300);
    await ok(() => !!field(d, 'Categoría'), 'leaving the budget offers a category');
    const select = field(d, 'Categoría');
    select.selectedIndex = [...select.options].findIndex(o => o.textContent === category.name);
    select.dispatchEvent(new Event('change', { bubbles: true }));
    d.querySelector('button[value="save"]').click();
    await ok(async () => (await inv('entries', { filter: { accountId: bank } })).rows.some(e => e.transferAccountId === fund && e.amount === -7500 && e.categoryId === category.id), 'it is recorded against ' + category.name);

    // The global add button.
    const qa = window.__finanzas; qa.capture = true;
    qa.lastMenu = null; $('.sidebar .add-any').click();
    await ok(() => ['Gasto', 'Transferencia', 'Préstamo', 'Inversión'].every(n => qa.lastMenu?.some(x => x && x[0] === n)), '"Agregar" offers every kind of thing');
    qa.capture = false;
    say(['Día a día', 'Planear', 'Lo mío'].every(t => $$('.sidebar .section').some(s => s.textContent === t)), 'the sidebar is grouped');

    // Family: a charge paid back.
    const member = await inv('add_family_member', { name: 'QA Mamá' });
    const charge = await inv('add_family_charge', { memberId: member.id, draft: { date: day, name: 'QA Súper', amount: 30000, payment: { kind: 'personal', accountId: bank } } });
    await inv('update_entry', { id: charge.entryId, entry: { date: day, amount: -30000, accountId: bank, payee: 'QA Súper', categoryId: null, notes: '', product: 'QA Playera', shop: null } });
    await open(`familia?familiar=${member.id}`);
    await ok(() => main().includes('Te debe') && main().includes('$300.00'), 'Familia says what is owed');
    await ok(() => $('#main .family-row').textContent.includes('QA Playera'), 'and what was bought');
    button('Me lo pagó').click(); await wait(400);
    button('Me lo pagó', '#main .editor').click();
    await ok(async () => (await inv('family_details', { memberId: member.id })).charges[0].reimbursedDate !== null, '"Me lo pagó" marks the charge');
    await ok(() => main().includes('Te pagó el'), 'and says when');
    button('Editar', '#main .family-context').click(); await wait(300);
    set($('#family-name'), 'QA Mamá 2');
    button('Guardar familiar').click();
    await ok(async () => (await inv('family_members')).some(m => m.name === 'QA Mamá 2'), 'a member can be renamed');

    // New screens.
    await open('suscripciones');
    await ok(() => main().includes('Netflix') && main().includes('al año'), 'Suscripciones lists the demo subscription with its yearly cost');
    noError('Suscripciones');
    await open('reportes');
    await ok(() => main().includes('Patrimonio') && main().includes('Te quedó') && $$('#main tbody tr').length > 1, 'Reportes shows the months and net worth');
    noError('Reportes');
    await open('calendario');
    await ok(() => $$('#main time').length >= 28 && main().includes('Este mes'), 'Calendario shows the month');
    $('#main [aria-label="Mes siguiente"], [aria-label="Mes siguiente"]').click();
    await ok(() => main().includes('Netflix'), 'and the charges of the next one');
    noError('Calendario');
    await open('tarjetas');
    await ok(() => main().includes('Tarjeta'), 'Tarjetas renders');
    noError('Tarjetas');
  } catch (e) { say(false, 'exception: ' + (e?.stack ?? e)); }
  inv('qa_log', { line: 'DONE' });
})();
