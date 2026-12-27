// Adding a card from the form that needs it (mine, with its terms, or a relative's), and the image and link of a goal.
(async () => {
  const { invoke } = window.__TAURI_INTERNALS__, wait = ms => invoke('qa_sleep', { ms });
  const say = (ok, msg) => invoke('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)];
  const until = async check => { for (let i = 0; i < 60; i++) { const v = await check(); if (v) return v; await wait(100); } return null; };
  const set = (el, value) => { el.value = value; el.dispatchEvent(new Event(el.tagName === 'SELECT' ? 'change' : 'input', { bubbles: true })); };
  const top = () => $$('dialog[open]').at(-1), press = (text, within = top()) => [...within.querySelectorAll('button')].find(b => b.textContent.trim() === text).click();
  const field = (text, within = top()) => [...within.querySelectorAll('label.field')].find(l => l.textContent.trim().startsWith(text)).querySelector('input,select');
  try {
    await wait(1500);
    const today = await invoke('today'), mom = await invoke('add_family_member', { name: 'Mamá' });
    const old = await invoke('add_family_card', { memberId: mom.id, alias: 'Santander mamá', lastFour: null });
    await invoke('add_family_subscription', { memberId: mom.id, draft: { name: 'HBO Max', amount: 23900, payment: { kind: 'external', cardId: old.id }, start: today, frequency: 'monthly', autoPost: false } });
    location.hash = 'suscripciones'; await wait(2500);
    (await until(() => $('button[aria-label^="Editar HBO Max"]'))).click(); await wait(500);
    const method = () => field('Método de pago', $$('dialog[open]')[0]);
    say(!!method(), 'the family subscription opens');

    // A relative's card, right in the form.
    set(method(), 'new:family'); await wait(200);
    set(field('Nombre de la tarjeta'), 'Santander mamá'); press('Guardar tarjeta');
    say(!!await until(() => top().querySelector('.err')?.textContent), 'a repeated name is refused');
    set(field('Nombre de la tarjeta'), 'BBVA mamá'); set(field('Últimos 4'), '7781'); press('Guardar tarjeta');
    say(!!await until(() => method().selectedOptions[0].textContent === 'BBVA mamá · •••• 7781'), `the new card is chosen (${method().selectedOptions[0].textContent})`);
    press('Datos de la tarjeta'); await wait(200);
    set(field('Últimos 4'), '0042'); press('Guardar tarjeta');
    say(!!await until(() => method().selectedOptions[0].textContent.endsWith('0042')), 'its data can be changed there');

    // One of mine, with its terms, on top of the same form.
    set(method(), 'new:mine'); await until(() => $$('dialog[open]').length === 2); await wait(300);
    set(field('Nombre'), 'Nu nueva'); set(field('Límite'), '20000'); set(field('Tasa'), '94.6'); set(field('Día de corte'), '25'); set(field('Día límite'), '5'); set(field('Pago mínimo'), '10');
    press('Crear cuenta');
    say(!!await until(() => $$('dialog[open]').length === 1 && method().selectedOptions[0].textContent.startsWith('Nu nueva')), `my new card is chosen and the form is still open (${method().selectedOptions[0].textContent})`);
    say(location.hash === '#suscripciones', 'the app stays on the page');
    const card = (await invoke('debts')).debts.find(d => d.name === 'Nu nueva');
    say(card?.terms?.cutDay === 25 && card.terms.creditLimit === 2000000, 'its terms were saved');
    say(!!await until(() => [...top().querySelectorAll('button')].some(b => b.textContent.trim() === 'Datos de la tarjeta')), 'its terms can be opened from the form');
    invoke('qa_log', { line: 'SHOT metodo' }); await wait(1500);
    press('Guardar cambios'); await until(() => !$('dialog[open]'));

    // The same in a subscription of mine.
    press('Suscripción', $('.topbar')); await wait(500);
    const mine = field('Cuenta');
    say([...mine.options].some(o => o.value === 'new:mine') && ![...mine.options].some(o => o.value === 'new:family'), 'a new subscription can add a card of mine');
    top().close(); await wait(200);

    // A goal: its icon opens the image dialog, the link shows its site and the note is apart.
    await invoke('save_wish', { id: null, draft: { name: 'Concierto de NSQK', price: 180200, url: 'https://www.ticketmaster.com.mx/nsqk', notes: 'Lo paga mi mamá. Mapa: https://boletia.com/mapa', categoryId: null, kind: 'viaje', targetDate: null, items: [] } });
    location.hash = 'deseos'; await wait(2500);
    const goal = () => $$('.wish').find(e => e.textContent.includes('NSQK'));
    say(goal().querySelector('.site b')?.textContent === 'ticketmaster.com.mx', 'the link shows its site');
    say(goal().querySelector('.note .text-link')?.textContent === 'boletia.com', 'a link in the note can be opened');
    goal().querySelector('.pic').click(); await wait(400);
    say(top()?.querySelector('#logo-title') && top().textContent.includes('Concierto de NSQK'), 'its icon opens the image dialog');
    top().close(); await wait(200);
    invoke('qa_log', { line: 'SHOT metas' }); await wait(1500);
  } catch (e) { say(false, 'exception: ' + (e.stack ?? e)); }
  invoke('qa_log', { line: 'DONE' });
})();
