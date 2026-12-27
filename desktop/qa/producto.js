// A purchase keeps its product and shop, every row has an icon instead of letters, and agents have their switches.
// `installSkill` is not clicked: it writes in the real home folder.
(async () => {
  const { invoke } = window.__TAURI_INTERNALS__;
  const wait = ms => invoke('qa_sleep', { ms });
  const say = (ok, msg) => invoke('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)];
  const text = e => e?.textContent.replace(/\s+/g, ' ').trim();
  const set = (input, value) => { input.value = value; input.dispatchEvent(new Event('input', { bubbles: true })); };
  const row = name => $$('#main tr.tx').find(r => r.querySelector('.edit-name')?.textContent.trim() === name);
  const icon = r => r?.querySelector('.merchant use')?.getAttribute('href');
  try {
    await wait(1500);
    for (const type of ['pointerdown', 'mousedown', 'click', 'dblclick']) window.addEventListener(type, e => { if (e.isTrusted) { e.stopImmediatePropagation(); e.preventDefault(); } }, true);
    const today = await invoke('today'), bank = (await invoke('accounts_overview')).find(a => a.name === 'Cuenta principal').id;
    const add = (payee, more = {}) => invoke('add_entry', { entry: { date: today, amount: -31900, accountId: bank, payee, categoryId: null, notes: '', product: '', shop: null, ...more } });
    await add('Amazon', { product: 'Philips OneBlade, 2 cuchillas' });
    await add('Mercado Libre', { product: 'Funda' });
    await add('Ulanimx', { product: 'Playera', shop: 'online' });
    await add('Zapatería Sol', { product: 'Tenis', shop: 'physical' });
    for (const p of ['HBO Max', "McDonald's Plaza Patria", 'Oxxo', 'Uber', 'App Tickets', 'GTA VI', 'Agua de caña', 'Bruno']) await add(p);
    await wait(1500);
    location.hash = 'movimientos'; await wait(1500);
    for (const [name, want] of [['Amazon', '#i-amazon'], ['Mercado Libre', '#i-handshake'], ['Ulanimx', '#i-package'], ['Zapatería Sol', '#i-store'], ['HBO Max', '#i-hbo'], ['Bruno', '#i-bag']]) say(icon(row(name)) === want, `${name}: ${icon(row(name))}`);
    say($$('#main .merchant').length > 0 && $$('#main .merchant').every(m => !text(m) && document.querySelector(m.querySelector('use').getAttribute('href'))), 'every row has an icon that exists, and no letters');
    say(text(row('Amazon').querySelector('small')) === 'Philips OneBlade, 2 cuchillas', 'the product is under the merchant');

    row('Amazon').click(); await wait(600);
    say(['Producto', 'Philips OneBlade, 2 cuchillas', 'Tienda', 'Amazon'].every(t => text($('dialog.detail[open]')).includes(t)), `the detail shows it: ${text($('dialog.detail[open]'))}`);
    $$('dialog[open] button').find(b => text(b) === 'Editar').click(); await wait(800);
    const form = () => $$('dialog[open]')[0], product = () => form().querySelector('input[placeholder="¿Qué compraste?"]');
    const shopOf = () => [...form().querySelectorAll('label.field')].find(l => text(l).startsWith('Dónde lo compraste'))?.querySelector('select');
    say(product()?.value === 'Philips OneBlade, 2 cuchillas' && shopOf()?.options.length === 5 && form().querySelectorAll('.brands button').length > 15, 'the form has the product, the five shops and the known logos');
    set(product(), 'Rasuradora');
    { const s = shopOf(); s.selectedIndex = [...s.options].findIndex(o => text(o) === 'Tienda física'); s.dispatchEvent(new Event('change', { bubbles: true })); } await wait(200);
    form().querySelector('button[value=save]').click(); await wait(1200);
    let saved = (await invoke('entries', { filter: { search: 'rasuradora' } })).rows;
    say(saved.length === 1 && saved[0].product === 'Rasuradora' && saved[0].shop === 'physical', `saved and found by product: ${JSON.stringify(saved.map(r => [r.product, r.shop]))}`);
    say(icon(row('Amazon')) === '#i-store', 'a chosen shop wins over the merchant name');
    const search = $('#main input[type=search]');
    set(search, 'rasura'); await wait(500);
    say($$('#main tr.tx').length === 1, 'the search box finds a product');
    set(search, ''); await wait(300);

    row('Bruno').click(); await wait(500);
    $$('dialog[open] button').find(b => text(b) === 'Poner imagen')?.click(); await wait(600);
    set($('dialog[open] input[type=url]'), 'http://ejemplo.com/a.png');; await wait(200);
    $$('dialog[open] button').find(b => text(b) === 'Usar enlace').click(); await wait(800);
    say(text($('dialog[open] [role=alert]'))?.includes('https://'), 'an image link must be https');
    set($('dialog[open] input[type=url]'), 'https://cdn.simpleicons.org/notion'); await wait(200);
    $$('dialog[open] button').find(b => text(b) === 'Usar enlace').click(); await wait(4000);
    $$('dialog[open]').forEach(d => d.close()); await wait(300);
    say(row('Bruno').querySelector('img.merchant')?.naturalWidth > 0, 'an image from a link shows in the list (needs network)');
    for (const page of ['suscripciones', 'proximos', 'resumen', 'familia']) {
      location.hash = page; await wait(1200);
      say($$('#main .merchant').every(m => !text(m) && (m.src || m.querySelector('use'))), `${page}: ${$$('#main .merchant').length} icons, no letters`);
    }
    location.hash = 'ajustes/agentes'; await wait(1200);
    const sw = name => $$('#main .setting').find(l => text(l.querySelector('b')) === name)?.querySelector('input');
    say(['Registrar y editar', 'Eliminar', 'Cambiar ajustes y perfiles'].every(n => sw(n)?.checked), 'agents may do everything by default');
    sw('Eliminar').click(); await wait(600);
    say((await invoke('get_settings')).agents_delete === false, 'turning one off is saved');
    sw('Eliminar').click(); await wait(600);
    say($$('#main button').some(b => /skill|Instalar en todos/.test(text(b))) || text($('#main')).includes('Instalada'), 'the skill can be installed');
    location.hash = window.__shot ?? 'movimientos'; await wait(1200);
    if (!window.__shot) { row('Ulanimx').querySelector('button[aria-label^="Editar"]').click(); await wait(800); }
  } catch (e) { await say(false, String(e?.stack ?? e)); }
  await invoke('qa_log', { line: 'DONE' });
})();
