// Everything that can be created can also be edited and removed, from its row and from its form, and comes back with undo.
(async () => {
  const { invoke } = window.__TAURI_INTERNALS__;
  const wait = ms => invoke('qa_sleep', { ms });
  const say = (ok, msg) => invoke('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const shot = async name => { document.querySelectorAll('dialog[open]').forEach(d => d.getAnimations().forEach(a => a.finish())); await wait(300); invoke('qa_log', { line: 'SHOT ' + name }); await wait(1800); };
  const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)];
  const text = e => e?.textContent.replace(/\s+/g, ' ').trim() ?? '';
  const until = async check => { for (let i = 0; i < 60; i++) { if (await check()) return true; await wait(100); } return false; };
  const set = (el, v, type = 'input') => { el.value = v; el.dispatchEvent(new Event(type, { bubbles: true })); };
  const form = () => $('dialog[open]');
  const field = label => $$('dialog[open] label.field').find(l => text(l).startsWith(label))?.querySelector('input,select');
  const press = (label, root = document) => [...root.querySelectorAll('button')].find(b => text(b) === label || b.getAttribute('aria-label') === label)?.click();
  const undo = async () => { await until(() => $('.toast.show button')); $('.toast.show button').click(); };
  const row = name => $$('#main .list .row').find(r => text(r.querySelector('.edit-name')) === name);
  const open = async page => { location.hash = page; await wait(1200); };
  try {
    await wait(1500);
    for (const type of ['pointerdown', 'mousedown', 'click', 'dblclick']) window.addEventListener(type, e => { if (e.isTrusted) { e.stopImmediatePropagation(); e.preventDefault(); } }, true);
    // Views chosen by another script stay in the webview: start from the default ones.
    for (const key of Object.keys(localStorage).filter(k => k.startsWith('finanzas.views.'))) localStorage.removeItem(key);
    const today = await invoke('today'), bank = (await invoke('accounts_overview')).find(a => a.name === 'Cuenta principal').id;

    // Subscriptions
    await open('suscripciones');
    press('Suscripción', $('#main')); await until(form);
    say(text($('#schedule-title')) === 'Nueva suscripción' && !$('dialog[open] .kind') && $$('dialog[open] .brands button').length >= 30, `a new subscription offers ${$$('dialog[open] .brands button').length} logos and no Pago/Ingreso`);
    say($$('dialog[open] .brands use').every(u => $(u.getAttribute('href'))), 'every logo exists');
    press('Crunchyroll', form()); await wait(200); set(field('Monto'), '129'); await wait(100);
    say(field('Nombre').value === 'Crunchyroll' && text($('dialog[open] .brands [aria-pressed=true]')) === '' && $('dialog[open] .brands [aria-pressed=true]')?.title === 'Crunchyroll', 'picking a logo writes the name');
    await shot('suscripcion-nueva');
    $('dialog[open] button[value=save]').click();
    say(await until(() => row('Crunchyroll')?.querySelector('use')?.getAttribute('href') === '#i-crunchyroll'), 'it is listed with its logo');
    await shot('suscripciones');
    // With a payment already recorded, which is what a real one has.
    const own = (await invoke('schedules')).find(v => v.schedule.name === 'Crunchyroll').schedule.id;
    press('Ya se pagó Crunchyroll', row('Crunchyroll')); await wait(1200);
    press('Eliminar Crunchyroll', row('Crunchyroll'));
    say(await until(() => !row('Crunchyroll')) && !(await invoke('schedules')).some(v => v.schedule.id === own), 'the trash on its row deletes it');
    say((await invoke('entries', { filter: { search: 'crunchyroll' } })).rows.length === 1, 'and its recorded payment stays');
    await undo(); say(await until(() => row('Crunchyroll')), 'undo brings it back');
    press('Editar Crunchyroll', row('Crunchyroll')); await until(form);
    say(text($('#schedule-title')) === 'Editar suscripción', 'editing it says so');
    press('Eliminar', form()); say(await until(() => !row('Crunchyroll') && !form()), 'and it can be deleted from the form');
    const mom = await invoke('add_family_member', { name: 'Mama' }), cash = await invoke('add_family_cash', { memberId: mom.id, alias: 'Cartera Mamá' });
    await invoke('add_family_subscription', { memberId: mom.id, draft: { name: 'Gym', amount: 110000, payment: { kind: 'external', cardId: cash.id }, start: today, frequency: 'monthly', autoPost: false } });
    await until(() => row('Gym')); press('Eliminar Gym', row('Gym')); await until(form);
    say(text(form()).includes('Se eliminará la suscripción'), 'a family one asks first');
    press('Sí, eliminar', form()); say(await until(() => !row('Gym') && !form()), 'and is deleted');

    // Family card
    await invoke('add_family_card', { memberId: mom.id, alias: 'Visa QA', lastFour: null });
    await open('familia'); await until(() => $$('#main button').some(b => text(b) === 'Visa QA'));
    press('Visa QA', $('#main')); await wait(600); press('Eliminar', $('#main'));
    say(await until(() => !$$('#main button').some(b => text(b) === 'Visa QA')), 'a family card can be deleted where it is edited');

    // Movements
    await invoke('add_entry', { entry: { date: today, amount: -13100, accountId: bank, payee: 'Prueba QA', categoryId: null, notes: '', product: '', shop: null } });
    await open('movimientos'); const tx = () => $$('#main tr.tx').find(r => text(r.querySelector('.edit-name')) === 'Prueba QA');
    await until(tx); press('Editar Prueba QA', tx()); await until(form);
    say($$('dialog[open] .brands button').length >= 20, `the movement form offers ${$$('dialog[open] .brands button').length} logos`);
    await shot('movimiento');
    press('Eliminar', form()); say(await until(() => !tx() && !form()), 'a movement can be deleted from its form');
    await undo(); say(await until(tx), 'undo brings it back');

    // Categories
    await open('presupuesto');
    const cat = name => $(`#main .budget-row[aria-label="${name}"]`);
    press('Categoría', $('#main')); await until(form); set(field('Nombre'), 'Mascota'); $$('dialog[open] .primary')[0].click();
    say(await until(() => cat('Mascota')), 'a category is created in Presupuesto');
    press('Editar Mascota', cat('Mascota')); await until(form); set(field('Nombre'), 'Perro'); press('Guardar', form());
    say(await until(() => cat('Perro') && !cat('Mascota')), 'renamed');
    press('Editar Perro', cat('Perro')); await until(form); press('Ocultar', form());
    say(await until(() => !cat('Perro') && text($('.hidden-ones')).includes('Perro')), 'hidden, and listed as hidden');
    press('Mostrar Perro'); say(await until(() => cat('Perro')), 'and shown again');
    await shot('presupuesto');

    // Goals
    const wish = await invoke('save_wish', { id: null, draft: { name: 'Lámpara QA', price: 50000, url: '', notes: '', categoryId: null, kind: 'compra', targetDate: null, items: null } });
    await invoke('archive_wish', { id: wish.id });
    await open('deseos'); $$('#main button, #main input').find(b => /rchivad|ogros/.test(text(b) + text(b.closest('label'))))?.click(); await wait(900);
    press('Reactivar', $$('#main .wish').find(w => text(w).includes('Lámpara QA')) ?? document);
    say(await until(async () => (await invoke('wishes', { archived: false })).some(w => w.wish.id === wish.id && !w.wish.archived)), 'an archived goal can be brought back');

    // Deudas: a statement to pay, and an installment
    // Off in the demo data, and the offer in Resumen may have been dismissed by another script.
    location.hash = 'ajustes/deudas'; await until(() => $('#main label.setting input'));
    { const sw = $$('#main label.setting').find(l => text(l).includes('Mostrar la página Deudas')).querySelector('input'); if (!sw.checked) sw.click(); await wait(600); }
    const d = new Date(today + 'T12:00'), ago = n => { const x = new Date(d); x.setDate(x.getDate() - n); return x; }, iso = x => `${x.getFullYear()}-${String(x.getMonth() + 1).padStart(2, '0')}-${String(x.getDate()).padStart(2, '0')}`;
    const visa = await invoke('create_account', { name: 'Visa QA', offBudget: true, opening: null, date: iso(ago(20)), card: null }).catch(e => { say(false, 'create_account: ' + e); });
    const id = visa ?? (await invoke('accounts_overview')).find(a => a.name === 'Visa QA').id;
    await invoke('set_card_terms', { accountId: id, terms: { creditLimit: 2000000, cutDay: ago(4).getDate(), dueDay: ago(-7).getDate(), annualRate: 9460, minPayment: 1668, lastFour: null } });
    await invoke('add_entry', { entry: { date: iso(ago(10)), amount: -273450, accountId: id, payee: 'Compra', categoryId: null, notes: '', product: '', shop: null } });
    await invoke('save_installment', { id: null, draft: { accountId: id, name: 'Laptop', total: 120000, months: 12, startDate: today, annualRate: 0 } });
    await open('deudas');
    say(await until(() => $('.compare') && $('.cycle') && $('.facts')), 'Deudas compares paying it all with the minimum');
    const over = $$('.track').every(t => t.scrollWidth <= t.clientWidth + 1);
    say(over && $$('.chip.warn').every(c => getComputedStyle(c).backgroundColor === 'rgba(0, 0, 0, 0)'), 'the bars fit and no state has a tinted box');
    await shot('deudas');
    press('Editar Laptop'); await until(form); press('Eliminar', form());
    say(await until(() => !text($('#main')).includes('Laptop')), 'an installment can be deleted from its form');
    await undo(); say(await until(() => text($('#main')).includes('Laptop')), 'undo brings it back');
  } catch (e) { await say(false, 'exception: ' + (e?.stack ?? e)); }
  invoke('qa_log', { line: 'DONE' });
})();
