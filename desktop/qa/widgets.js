// Resumen editor: every widget can be dragged anywhere, resized both ways, hidden and added back, and its content fits every size.
(async () => {
  const inv = (c, a) => window.__TAURI_INTERNALS__.invoke(c, a);
  const wait = ms => inv('qa_sleep', { ms });
  const say = (ok, msg) => inv('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)];
  const fire = (type, el, x, y) => el.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, pointerId: 1, isPrimary: true, button: 0 }));
  const w = id => $(`[data-widget="${id}"]`);
  const area = id => w(id).style.gridArea;
  const ids = () => $$('[data-widget]').map(e => e.dataset.widget);
  const button = text => $$('button').find(b => b.textContent.trim() === text);
  const overlaps = () => {
    const boxes = $$('[data-widget]').map(e => [e.dataset.widget, e.getBoundingClientRect()]);
    return boxes.flatMap(([a, r], i) => boxes.slice(i + 1).filter(([, q]) => r.left < q.right - 1 && q.left < r.right - 1 && r.top < q.bottom - 1 && q.top < r.bottom - 1).map(([b]) => `${a}/${b}`));
  };
  async function drag(id, to, release = true) {
    const h = w(id).querySelector('.handle'), r = h.getBoundingClientRect(), x = r.left + 20, y = r.top + 20;
    fire('pointerdown', h, x, y);
    for (let i = 1; i <= 8; i++) { fire('pointermove', window, x + (to.x - x) * i / 8, y + (to.y - y) * i / 8); await wait(30); }
    if (release) { fire('pointerup', window, to.x, to.y); await wait(500); }
  }
  // Content that is cut off and cannot be scrolled to.
  const cut = () => $$('[data-widget]').flatMap(e => {
    const b = e.querySelector('.body').getBoundingClientRect();
    return [...e.querySelectorAll('.body *')].filter(n => {
      if (n.closest('.tip, .list, .spend, svg') || !n.getClientRects().length) return false;
      const r = n.getBoundingClientRect();
      return r.bottom > b.bottom + 1 || r.right > b.right + 1 || r.top < b.top - 1;
    }).slice(0, 1).map(n => `${e.dataset.widget}:${n.className || n.tagName}`);
  });
  try {
    await wait(1500);
    // Money set aside adds a fifth figure to "Te sobra": every widget must still fit.
    const main0 = (await inv('accounts_overview')).find(a => a.name === 'Cuenta principal');
    const pocket = await inv('create_pocket', { parentId: main0.id, name: 'Viaje' });
    await inv('save_transfer', { id: null, from: main0.id, to: pocket, amount: 90000, date: await inv('today'), notes: '', categoryId: null });
    await inv('save_dashboard_layout', { layout: 'null' });
    location.hash = 'proximos'; await wait(300); location.hash = 'resumen'; await wait(1200);
    const y0 = ids().map(area).join();
    button('Personalizar').click(); await wait(500);
    say(ids().map(area).join() === y0 && !overlaps().length, 'entering the editor moves nothing');
    say(w('hero').textContent.includes('Apartado'), 'the money set aside is in Te sobra');
    say(cut().length === 0, `default sizes fit ${cut()}`);

    const main = $('.main');
    for (const id of ids()) {
      // To the top left corner, wherever it was.
      main.scrollTop = 0; w(id).scrollIntoView({ block: 'nearest' }); await wait(60);
      const g = $('.dash').getBoundingClientRect();
      await drag(id, { x: g.left + 20, y: g.top + 20 });
      say(area(id).startsWith('1 / 1 /') && !overlaps().length, `${id} dragged to the first cell (${area(id)}) ${overlaps()}`);
    }
    main.scrollTop = 0; await wait(60);
    const before = ids().map(i => i + area(i)).join();
    const g = $('.dash').getBoundingClientRect();
    await drag(ids()[0], { x: g.left + g.width / 2, y: g.top + 300 }, false);
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })); await wait(500);
    say(ids().map(i => i + area(i)).join() === before && !$('.floating'), 'Escape cancels a drag');

    button('Restablecer').click(); await wait(400);
    // Auto-scroll: hold a widget at the bottom edge.
    main.scrollTop = 0; await wait(60);
    const view = main.getBoundingClientRect();
    await drag('hero', { x: g.left + 40, y: view.bottom - 5 }, false); await wait(700);
    say(main.scrollTop > 100, `holding at the edge scrolls (${Math.round(main.scrollTop)}px)`);
    fire('pointerup', window, g.left + 40, view.bottom - 5); await wait(500);
    say(!overlaps().length && !area('hero').startsWith('1 /'), `dropped further down (${area('hero')})`);

    button('Restablecer').click(); await wait(400); main.scrollTop = 0; await wait(60);
    const grip = w('pagos').querySelector('.grip'), r = grip.getBoundingClientRect();
    fire('pointerdown', grip, r.left + 10, r.top + 10);
    for (let i = 1; i <= 6; i++) { fire('pointermove', window, r.left + 10, r.top + 10 + 20 * i); await wait(30); }
    fire('pointerup', window, r.left + 10, r.top + 130); await wait(400);
    say(area('pagos').endsWith('span 3 / span 2'), `the corner changes the height (${area('pagos')})`);
    say(!overlaps().length, `resize leaves no overlaps ${overlaps()}`);

    const h = w('pagos').querySelector('.handle'); h.focus();
    h.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true, cancelable: true })); await wait(500);
    say(area('pagos').split(' / ')[1] !== '5' && document.activeElement === w('pagos').querySelector('.handle'), `arrow key moves it and keeps focus (${area('pagos')})`);

    w('kpis').querySelector('.remove').click(); await wait(300);
    say(!w('kpis') && !!button('Indicadores'), 'hiding sends it to the gallery');
    for (const b of $$('.gallery button:not(.primary)')) { b.click(); await wait(80); }
    await wait(500);
    say(!!w('saldo') && !$('.gallery button:not(.primary)') && !overlaps().length, 'every widget can be added');
    for (const [i, name] of ['S', 'M', 'L', 'XL'].entries()) {
      for (const id of ids()) w(id).querySelectorAll('.sizes button')[i].click();
      await wait(500);
      say(!overlaps().length && !cut().length, `size ${name} fits ${cut()} ${overlaps()}`);
    }
    // The narrow grid.
    button('Restablecer').click(); await wait(300);
    $('.page').style.width = '654px'; await wait(600);
    say($('.dash').style.getPropertyValue('--cols') === '4' && !overlaps().length && !cut().length, `narrow window fits ${cut()} ${overlaps()}`);
    $('.page').style.width = ''; await wait(400);
  } catch (e) { say(false, 'exception: ' + e + ' ' + e.stack); }
  inv('qa_log', { line: 'DONE' });
})();
