// Calendario: what a family member pays shows with the payer's name, in the day cell and in the month's list.
(async () => {
  const { invoke } = window.__TAURI_INTERNALS__;
  const wait = ms => invoke('qa_sleep', { ms });
  const say = (ok, msg) => invoke('qa_log', { line: (ok ? 'PASS ' : 'FAIL ') + msg });
  try {
    await wait(1500);
    const now = new Date(), start = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, '0')}-25`;
    const mom = await invoke('add_family_member', { name: 'Mama' });
    const cash = await invoke('add_family_cash', { memberId: mom.id, alias: 'Cartera Mamá' });
    await invoke('add_family_subscription', { memberId: mom.id, draft: { name: 'Gym', amount: 110000, payment: { kind: 'external', cardId: cash.id }, start, frequency: 'monthly', autoPost: false } });
    location.hash = 'calendario'; await wait(1500);
    const cell = document.querySelector('.event.family')?.textContent;
    say(cell === 'Gym · lo paga Mama', `the day shows who pays: "${cell}"`);
    const row = [...document.querySelectorAll('.list .row')].find(r => r.querySelector('.title').textContent === 'Gym')?.textContent;
    say(!!row?.includes('Lo paga Mama') && row.includes('1,100.00'), `the month's list shows the full amount: "${row}"`);
    const day = document.querySelector('.event.family').closest('.day'), pop = document.querySelector('.day-pop');
    day.dispatchEvent(new MouseEvent('mouseenter')); await wait(500);
    say(pop.matches(':popover-open') && pop.textContent.includes('Gym') && pop.textContent.includes('1,100.00'), `hovering the day previews it in full: "${pop.textContent}"`);
    const a = day.getBoundingClientRect(), b = pop.getBoundingClientRect();
    say((b.top >= a.bottom || b.bottom <= a.top) && b.left >= 0 && b.right <= innerWidth, 'the preview sits next to the day, inside the window');
    day.dispatchEvent(new MouseEvent('mouseleave')); await wait(400);
    say(!pop.matches(':popover-open'), 'leaving the day hides the preview');
    day.dispatchEvent(new MouseEvent('mouseenter')); await wait(500);
    day.click(); await wait(400);
    const dialog = document.querySelector('dialog[aria-labelledby="day-title"]');
    say(dialog.open && !pop.matches(':popover-open') && dialog.textContent.includes('Lo paga Mama'), `clicking opens the day's dialog: "${dialog.textContent}"`);
    dialog.click(); await wait(200);
    say(!dialog.open, 'clicking outside closes it');
    day.click(); await wait(300);
  } catch (e) { say(false, 'exception: ' + JSON.stringify(e) + e); }
  invoke('qa_log', { line: 'DONE' });
})();
