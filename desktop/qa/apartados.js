// Apartados: create a cajita with money, take some out, undo, and it stays out of the sidebar accounts.
(async () => {
  const wait = ms => window.__TAURI_INTERNALS__.invoke('qa_sleep', { ms });
  const say = (ok, msg) => window.__TAURI_INTERNALS__.invoke('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  const $ = s => document.querySelector(s);
  const ok = async (check, message) => { let pass = false; for (let i = 0; i < 40 && !(pass = !!(await check())); i++) await wait(100); say(pass, message()); };
  const set = (el, v) => { el.value = v; el.dispatchEvent(new Event('input', { bubbles: true })); };
  const button = (root, text) => [...root.querySelectorAll('button')].find(b => b.textContent.includes(text));
  const dlg = () => $('dialog[open]');
  const row = () => [...document.querySelectorAll('.pocket')].find(r => r.textContent.includes('QA Ahorro'));
  try {
    await wait(1200); location.hash = 'apartados'; await wait(900);
    button($('.topbar'), 'Nueva cajita').click(); await wait(400);
    button(dlg(), 'Crear').click(); await wait(300);
    await ok(() => dlg().querySelector('.err')?.textContent.includes('nombre'), () => 'empty name rejected');
    set(dlg().querySelector('input'), 'QA Ahorro'); set(dlg().querySelector('input.num'), '900');
    button(dlg(), 'Crear').click(); await wait(1500);
    await ok(() => !dlg() && row()?.textContent.includes('$900.00'), () => `cajita created with $900: "${row()?.textContent.replace(/\s+/g, ' ')}"`);
    await ok(() => $('.hero').textContent.includes('900'), () => 'total set aside shows');
    await ok(() => $('.group').textContent.includes('Guardado en Cuenta principal') && /Salió de\s+Cuenta principal/.test(row().textContent), () => `says where it is and where it came from: "${row().textContent.replace(/\s+/g, ' ')}"`);
    await ok(() => ![...document.querySelectorAll('.sidebar .account-label')].some(a => a.textContent.includes('QA Ahorro')), () => 'not listed as one more account in the sidebar');
    $('.group header .text-link').click(); await wait(900);
    await ok(() => $('[aria-label="Cajitas de esta cuenta"]')?.textContent.includes('QA Ahorro'), () => 'the account page shows its cajitas');
    location.hash = 'apartados'; await wait(900);
    button(row(), 'Sacar').click(); await wait(300);
    set(dlg().querySelector('input.num'), '400'); dlg().querySelector('.dlg-f .primary').click(); await wait(1500);
    await ok(() => row()?.textContent.includes('$500.00'), () => 'taking out leaves $500');
    button($('.toast'), 'Deshacer').click(); await wait(1500);
    await ok(() => row()?.textContent.includes('$900.00'), () => 'undo restores $900');
    button(row(), 'Sacar').click(); await wait(300);
    button(dlg(), 'Sacar todo').click(); await wait(200);
    await ok(() => dlg().querySelector('.preview')?.textContent.includes('quedarán $0.00'), () => `the result is shown before confirming: "${dlg().querySelector('.preview')?.textContent.trim()}"`);
    dlg().close(); await wait(200);
    button(row(), 'Apartar').click(); await wait(300);
    const from = dlg().querySelector('select'); from.selectedIndex = 1; from.dispatchEvent(new Event('change', { bubbles: true }));
    const other = from.options[1].textContent.split(' · ')[0].trim();
    set(dlg().querySelector('input.num'), '100'); button(dlg(), 'Apartar').click(); await wait(1500);
    await ok(() => row()?.textContent.includes('$1,000.00') && $('.page').textContent.includes(`desde ${other}`), () => `money from another account is named: ${other}`);
  } catch (e) { say(false, 'exception: ' + e); }
  window.__TAURI_INTERNALS__.invoke('qa_log', { line: 'DONE' });
})();
