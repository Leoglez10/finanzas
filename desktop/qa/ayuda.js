// "My mum pays this": who pays part of a debt, a payment or a goal, and only my part is counted.
(async () => {
  const { invoke } = window.__TAURI_INTERNALS__, wait = ms => invoke('qa_sleep', { ms });
  const say = (ok, msg) => invoke('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)];
  const until = async check => { for (let i = 0; i < 60; i++) { const v = await check(); if (v) return v; await wait(100); } return null; };
  const set = (el, v) => { el.value = v; el.dispatchEvent(new Event(el.tagName === 'SELECT' ? 'change' : 'input', { bubbles: true })); };
  const top = () => $$('dialog[open]').at(-1), text = e => e?.textContent.replace(/\s+/g, ' ').trim() ?? '';
  const press = (label, root = top()) => [...root.querySelectorAll('button')].find(b => text(b) === label || b.getAttribute('aria-label') === label).click();
  const field = label => [...top().querySelectorAll('label.field')].find(l => text(l).startsWith(label)).querySelector('input,select');
  const closed = () => until(() => !$('dialog[open]'));
  try {
    await wait(1500);
    for (const key of Object.keys(localStorage).filter(k => k.startsWith('finanzas.views.'))) localStorage.removeItem(key);
    const today = await invoke('today'), bank = (await invoke('accounts_overview')).find(a => a.name === 'Cuenta principal').id;
    const debt = async () => (await invoke('debts')).debts.find(d => d.name === 'Nu QA');
    const nu = await invoke('create_account', { name: 'Nu QA', offBudget: false, opening: -273450, date: today, card: null });
    await invoke('set_card_terms', { accountId: nu, terms: { creditLimit: 2000000, cutDay: null, dueDay: null, annualRate: null, minPayment: null, lastFour: null } });

    // Deudas is off in the demo data.
    location.hash = 'ajustes/deudas'; await until(() => $('#main label.setting input'));
    { const sw = $$('#main label.setting').find(l => text(l).includes('Mostrar la página Deudas')).querySelector('input'); if (!sw.checked) sw.click(); await wait(600); }

    // The debt: a person who is not in the app yet is added right there.
    location.hash = 'deudas'; await until(() => $('[aria-label="Quién paga Nu QA"]'));
    press('Quién paga Nu QA', $('#main')); await until(top); await wait(300);
    if ([...field('Te ayuda').options].length > 1) set(field('Te ayuda'), '0');
    await wait(100); set(field('Nombre'), 'Mamá QA'); set(field('Paga'), '9999'); await wait(100); press('Guardar');
    say(!!await until(() => top()?.querySelector('.err')), 'more than the debt is refused');
    set(field('Paga'), '1500'); await wait(150);
    say(text(top().querySelector('.mine b')) === '$1,234.50', `it says what is left for me (${text(top().querySelector('.mine b'))})`);
    invoke('qa_log', { line: 'SHOT dialogo' }); await wait(4000);
    press('Guardar'); await closed();
    say((await debt()).mine === 123450 && (await debt()).help.name === 'Mamá QA', 'the debt keeps 1,500 for mum and 1,234.50 for me');
    say(!!await until(() => $('#main').textContent.includes('Mamá QA paga $1,500.00 · a ti te tocan $1,234.50')), 'Deudas says so');
    invoke('qa_log', { line: 'SHOT deudas' }); await wait(1500);

    // The ticket: she pays it all.
    const draft = { name: 'Boleto NSQK', amount: -180200, accountId: bank, categoryId: null, payee: '', frequency: 'monthly', interval: 1, start: today, skipWeekend: false, autoPost: false, once: true };
    const id = await invoke('save_schedule', { id: null, draft });
    location.hash = 'proximos'; await wait(1500);
    const row = () => $$('#main .row').find(r => text(r.querySelector('.edit-name')) === 'Boleto NSQK');
    row().querySelector('.edit-name').click(); await until(top); await wait(200);
    press('Quién lo paga'); await until(() => $('#help-title')); await wait(400);
    say(field('Paga').value === '1802.00', 'it proposes the whole amount');
    set(field('Te ayuda'), [...field('Te ayuda').options].find(o => o.text === 'Mamá QA').value); await wait(100); press('Guardar'); await closed();
    const item = (await invoke('upcoming')).find(u => u.scheduleId === id);
    say(item.amount === -180200 && item.mine === 0, 'nothing of it is mine to pay');
    say(!!await until(() => text(row()).includes('Lo paga Mamá QA')), 'Próximos says who pays it');
    invoke('qa_log', { line: 'SHOT proximos' }); await wait(1500);
    press('Registrar', row()); await until(top); await wait(300);
    say(field('¿De dónde').value === '', 'recording it asks where the money came from, not my account');
    top().close(); await wait(300);
    row().querySelector('.edit-name').click(); await until(top); await wait(300);
    say(text(top()).includes('Quién lo pagaMamá QA'), 'its details say it too');
    invoke('qa_log', { line: 'SHOT detalle' }); await wait(4000);
    top().close(); await wait(200);

    // Deleting it and undoing brings back who paid it.
    [...$$('#main button')].find(b => b.getAttribute('aria-label') === 'Eliminar Boleto NSQK').click();
    await until(() => text($('.toast.show')).includes('Eliminaste')); $('.toast.show button').click();
    const back = await until(async () => (await invoke('schedules')).find(v => v.schedule.name === 'Boleto NSQK' && v.help));
    say(back?.help.amount === 180200, 'undoing a removal keeps who pays');

    // The goal.
    await invoke('save_wish', { id: null, draft: { name: 'Concierto QA', price: 180200, url: '', notes: '', categoryId: null, kind: 'experiencia', targetDate: null, items: [] } });
    location.hash = 'deseos'; await wait(1500);
    const goal = () => $$('.wish').find(e => e.textContent.includes('Concierto QA'));
    goal().querySelector('[aria-label="Quién paga Concierto QA"]').click(); await until(() => $('#help-title')); await wait(400);
    set(field('Te ayuda'), [...field('Te ayuda').options].find(o => o.text === 'Mamá QA').value); set(field('Paga'), '1000'); await wait(100); press('Guardar'); await closed();
    say(!!await until(() => text(goal()).includes('Mamá QA paga $1,000.00 · a ti te tocan $802.00')), 'the goal says who pays and my part');
    goal().scrollIntoView(); invoke('qa_log', { line: 'SHOT meta' }); await wait(1500);

    // The money arrived.
    location.hash = 'deudas'; await until(() => $('[aria-label="Quién paga Nu QA"]'));
    press('Quién paga Nu QA', $('#main')); await until(() => $('#help-title')); await wait(400);
    press('Ya puso su parte'); await closed();
    say((await debt()).mine === 273450, 'once she gives it, the whole debt is mine again');
    await until(() => text($('.toast.show')).includes('lo pagas tú')); $('.toast.show button').click();
    say(!!await until(async () => (await debt()).mine === 123450), 'and that can be undone');
  } catch (e) { say(false, 'exception: ' + (e.stack ?? e)); }
  invoke('qa_log', { line: 'DONE' });
})();
