//! What a family member pays of something of yours: only the rest is yours to pay.
use chrono::NaiveDate;
use finanzas_core::{service::*, store::Store, *};

fn day(m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(2026, m, d).unwrap() }
struct Seed { store: Store, bank: Id, card: Id, category: Id, mom: Id }
fn seed() -> Seed {
    let store = Store::open_in_memory().unwrap();
    let account = |name: &str| store.insert_account(&Account { id: 0, name: name.into(), off_budget: false, closed: false, sort_order: 0.0 }).unwrap();
    let (bank, card) = (account("Banco"), account("Nu"));
    let group = store.insert_category_group(&CategoryGroup { id: 0, name: "Gastos".into(), is_income: false, sort_order: 0.0 }).unwrap();
    let category = store.insert_category(&Category { id: 0, name: "Ocio".into(), hidden: false, sort_order: 0.0, group_id: Some(group) }).unwrap();
    for (account, amount) in [(bank, 500_000), (card, -273_450)] {
        store.insert_entry(&Entry { id: 0, date: day(11, 1), amount, notes: String::new(), cleared: true, account_id: Some(account), category_id: None, payee_id: None, schedule_id: None }).unwrap();
    }
    store.set_budget(202611, category, 300_000).unwrap();
    let mom = store.add_family_member("Mamá").unwrap().id;
    Seed { store, bank, card, category, mom }
}
fn once(amount: Cents, account_id: Option<Id>) -> ScheduleDraft {
    ScheduleDraft { name: "Boleto NSQK".into(), amount, account_id, category_id: None, payee: String::new(), frequency: Frequency::Monthly, interval: 1, start: day(11, 20), skip_weekend: false, auto_post: false, once: Some(true) }
}
fn wish(category: Id, items: Option<Vec<WishItemDraft>>) -> WishDraft {
    WishDraft { name: "NSQK".into(), price: 180_200, url: String::new(), notes: String::new(), category_id: Some(category), kind: WishKind::Experiencia, target_date: Some(day(12, 10)), items }
}
fn only(store: &mut Store) -> WishView { list_wishes(store, day(11, 10), true).unwrap().remove(0) }

#[test]
fn a_debt_shared_with_someone_leaves_only_your_part() {
    let Seed { mut store, card, bank, mom, .. } = seed();
    set_help(&mut store, HelpFor::Account(card), Some((mom, Some(150_000)))).unwrap();
    let view = debts(&store, day(11, 10)).unwrap();
    let d = &view.debts[0];
    assert_eq!((d.debt, d.mine, d.help.as_ref().map(|h| (h.name.as_str(), h.amount))), (273_450, 123_450, Some(("Mamá", 150_000))));
    assert_eq!((view.total, view.mine), (273_450, 123_450));
    // More than what is owed, nothing owed, and nobody: refused, and the previous answer stays.
    assert!(set_help(&mut store, HelpFor::Account(card), Some((mom, Some(273_451)))).is_err());
    assert!(set_help(&mut store, HelpFor::Account(card), Some((mom, Some(0)))).is_err());
    assert!(set_help(&mut store, HelpFor::Account(bank), Some((mom, None))).is_err());
    assert!(set_help(&mut store, HelpFor::Account(card), Some((mom + 9, None))).is_err());
    assert_eq!(debts(&store, day(11, 10)).unwrap().mine, 123_450);
    // Once it arrives, it is all yours again.
    set_help(&mut store, HelpFor::Account(card), None).unwrap();
    assert_eq!(debts(&store, day(11, 10)).unwrap().mine, 273_450);
}

#[test]
fn a_payment_someone_else_makes_takes_nothing_from_you() {
    let Seed { mut store, bank, category, mom, .. } = seed();
    let ticket = save_schedule(&mut store, None, &once(-180_200, Some(bank))).unwrap();
    let goal = save_wish(&mut store, None, wish(category, None)).unwrap();
    assert_eq!(evaluate_wish(&mut store, goal.id, day(11, 10)).unwrap().upcoming_outflows, 180_200);
    set_help(&mut store, HelpFor::Schedule(ticket), Some((mom, None))).unwrap();
    let next = upcoming(&store, day(11, 10), 30).unwrap().remove(0);
    assert_eq!((next.amount, next.mine, next.projected_balance, next.help.map(|h| h.name)), (-180_200, 0, Some(500_000), Some("Mamá".into())));
    assert_eq!(evaluate_wish(&mut store, goal.id, day(11, 10)).unwrap().upcoming_outflows, 0);
    // It never comes out of your account by itself; her card or cash records it.
    assert!(pay_schedule(&mut store, ticket, &Paid::default()).is_err());
    assert!(save_schedule(&mut store, Some(ticket), &ScheduleDraft { auto_post: true, ..once(-180_200, Some(bank)) }).is_err());
    let cash = save_family_cash(&store, mom);
    assert!(pay_schedule(&mut store, ticket, &Paid { card_id: Some(cash), ..Default::default() }).unwrap().charge.is_some());
}
fn save_family_cash(store: &Store, mom: Id) -> Id { store.add_family_card(mom, "Efectivo").unwrap().id }

#[test]
fn an_unpaid_payment_without_account_does_not_block_you_when_someone_else_pays_it() {
    let Seed { mut store, category, mom, .. } = seed();
    let ticket = save_schedule(&mut store, None, &once(-180_200, None)).unwrap();
    let goal = save_wish(&mut store, None, wish(category, None)).unwrap();
    assert_eq!(evaluate_wish(&mut store, goal.id, day(11, 10)).unwrap().status, "unknown");
    set_help(&mut store, HelpFor::Schedule(ticket), Some((mom, None))).unwrap();
    assert_ne!(evaluate_wish(&mut store, goal.id, day(11, 10)).unwrap().status, "unknown");
}

#[test]
fn half_a_payment_counts_only_your_half() {
    let Seed { mut store, bank, mom, .. } = seed();
    let gym = save_schedule(&mut store, None, &ScheduleDraft { name: "Gym".into(), once: None, ..once(-110_000, Some(bank)) }).unwrap();
    set_help(&mut store, HelpFor::Schedule(gym), Some((mom, Some(55_000)))).unwrap();
    let next = upcoming(&store, day(11, 10), 30).unwrap().remove(0);
    assert_eq!((next.amount, next.mine, next.projected_balance), (-110_000, -55_000, Some(445_000)));
    assert_eq!(schedule_views(&store).unwrap()[0].help.as_ref().map(|h| h.amount), Some(55_000));
    assert_eq!((subscriptions(&store).unwrap()[0].amount, subscriptions(&store).unwrap()[0].monthly), (110_000, 55_000));
    // An income is nobody's to help with.
    let salary = save_schedule(&mut store, None, &ScheduleDraft { name: "Nómina".into(), ..once(100_000, Some(bank)) }).unwrap();
    assert!(set_help(&mut store, HelpFor::Schedule(salary), Some((mom, None))).is_err());
}

#[test]
fn a_goal_asks_you_only_for_your_part() {
    let Seed { mut store, bank, category, mom, .. } = seed();
    let items = vec![WishItemDraft { id: None, name: "Entrada".into(), amount: 100_000, paid: false }, WishItemDraft { id: None, name: "Hotel".into(), amount: 80_200, paid: false }];
    let goal = save_wish(&mut store, None, wish(category, Some(items))).unwrap();
    reserve_wish(&mut store, goal.id, 100_000, day(11, 10)).unwrap();
    set_help(&mut store, HelpFor::Wish(goal.id), Some((mom, Some(150_000)))).unwrap();
    let v = only(&mut store);
    // What you had set aside beyond your part is released, and the history says so.
    assert_eq!((v.wish.reserved, v.contributions.iter().map(|c| c.amount).sum::<i64>()), (30_200, 30_200));
    assert_eq!((v.plan.unwrap().remaining, v.evaluation.budget_shortfall), (0, Some(0)));
    assert!(reserve_wish(&mut store, goal.id, 30_201, day(11, 10)).is_err());
    // Editing the goal keeps who helps; completing it records only what you pay.
    let edited = save_wish(&mut store, Some(goal.id), WishDraft { notes: "x".into(), items: None, ..wish(category, None) }).unwrap();
    assert_eq!(edited.help.map(|h| h.amount), Some(150_000));
    let done = complete_wish(&mut store, goal.id, bank, day(11, 10)).unwrap();
    assert_eq!(done.entries.iter().map(|e| e.amount).collect::<Vec<_>>(), vec![-30_200]);
}

#[test]
fn help_goes_away_with_what_it_was_for_and_protects_its_member() {
    let Seed { mut store, bank, mom, .. } = seed();
    let ticket = save_schedule(&mut store, None, &once(-180_200, Some(bank))).unwrap();
    set_help(&mut store, HelpFor::Schedule(ticket), Some((mom, None))).unwrap();
    assert!(delete_family_member(&store, mom).is_err());
    delete_schedule(&store, ticket).unwrap();
    delete_family_member(&store, mom).unwrap();
}

#[test]
fn a_debt_paid_down_uses_up_the_right_part() {
    let mine = |store: &Store| { let v = debts(store, day(11, 30)).unwrap(); (v.total, v.mine) };
    let deposit = |store: &mut Store, account, amount| { add_entry(store, NewEntry { date: day(11, 12), amount, account_id: account, cleared: true, ..Default::default() }).unwrap(); };
    let transfer = |store: &mut Store, from, to, amount| { add_transfer(store, from, to, amount, day(11, 13), "", None).unwrap(); };
    // She pays the card herself: her part goes down, not yours.
    let Seed { mut store, card, bank, mom, .. } = seed();
    set_help(&mut store, HelpFor::Account(card), Some((mom, Some(150_000)))).unwrap();
    deposit(&mut store, card, 100_000);
    assert_eq!(mine(&store), (173_450, 123_450));
    deposit(&mut store, card, 50_000);
    assert_eq!((mine(&store), debts(&store, day(11, 30)).unwrap().debts[0].help.is_none()), ((123_450, 123_450), true));
    // You pay your part from your account: hers stays.
    set_help(&mut store, HelpFor::Account(card), Some((mom, Some(23_450)))).unwrap();
    transfer(&mut store, bank, card, 100_000);
    assert_eq!(mine(&store), (23_450, 0));
    // Paid off, it is over: the next purchase is all yours.
    transfer(&mut store, bank, card, 23_450);
    deposit(&mut store, card, -40_000);
    assert_eq!(mine(&store), (40_000, 40_000));
}

#[test]
fn what_someone_else_pays_is_not_asked_and_finished_help_does_not_hold_the_member() {
    let Seed { mut store, bank, mom, .. } = seed();
    let ticket = save_schedule(&mut store, None, &once(-180_200, Some(bank))).unwrap();
    assert_eq!(pending_payments(&store, day(11, 20), 3).unwrap().len(), 1);
    set_help(&mut store, HelpFor::Schedule(ticket), Some((mom, None))).unwrap();
    assert!(pending_payments(&store, day(11, 20), 3).unwrap().is_empty());
    assert!(delete_family_member(&store, mom).unwrap_err().to_string().contains("ayuda"));
    skip_schedule(&mut store, ticket, None).unwrap();
    delete_family_member(&store, mom).unwrap();
}
