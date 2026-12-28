//! What is left to assign is real money, and the month suggested from debts, payments and habits.
use chrono::NaiveDate;
use finanzas_core::{service::{self, *}, store::Store, *};

fn day(m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(2026, m, d).unwrap() }
struct Seed { store: Store, bank: Id, card: Id, salary: Id, food: Id, debts: Id, mom: Id }
fn seed() -> Seed {
    let mut store = Store::open_in_memory().unwrap();
    let bank = create_account(&mut store, "Banco", false, None, day(9, 1), None).unwrap().id;
    let card = create_account(&mut store, "Nu", true, None, day(9, 1), None).unwrap().id;
    set_card_terms(&store, card, Some(CardTerms { cut_day: Some(25), due_day: Some(5), min_payment: Some(1_000), ..Default::default() })).unwrap();
    let income = store.insert_category_group(&CategoryGroup { id: 0, name: "Ingresos".into(), is_income: true, sort_order: 0.0 }).unwrap();
    let group = save_category_group(&mut store, None, "Gastos").unwrap().id;
    let salary = create_category(&mut store, income, "Sueldo").unwrap().id;
    let food = create_category(&mut store, group, "Comida").unwrap().id;
    let debts = create_category(&mut store, group, "Deudas").unwrap().id;
    let mom = store.add_family_member("Mamá").unwrap().id;
    Seed { store, bank, card, salary, food, debts, mom }
}
impl Seed {
    fn entry(&self, account: Id, category: Option<Id>, amount: Cents, date: NaiveDate) {
        self.store.insert_entry(&Entry { id: 0, date, amount, notes: String::new(), cleared: true, account_id: Some(account), category_id: category, payee_id: None, schedule_id: None }).unwrap();
    }
    fn to_budget(&self) -> Cents { budget_month(&self.store, 202612).unwrap().to_budget }
    fn suggest(&self) -> BudgetSuggestion { suggest_budget(&self.store, day(12, 27)).unwrap() }
    fn apply(&self) { for s in self.suggest().categories { self.store.set_budget(202612, s.category_id, s.after).unwrap(); } }
}
fn bill(name: &str, amount: Cents, account_id: Option<Id>, category_id: Option<Id>, start: NaiveDate) -> ScheduleDraft {
    ScheduleDraft { name: name.into(), amount, account_id, category_id, payee: String::new(), frequency: Frequency::Monthly, interval: 1, start, skip_weekend: false, auto_post: false, once: Some(true) }
}
fn parts(s: &BudgetSuggestion, id: Id) -> Vec<(&'static str, Cents)> {
    s.categories.iter().find(|c| c.category_id == id).map(|c| c.parts.iter().map(|p| (p.kind, p.amount)).collect()).unwrap_or_default()
}

#[test]
fn money_that_left_or_entered_without_a_category_changes_what_is_left_to_assign() {
    let mut s = seed();
    s.entry(s.bank, Some(s.salary), 1_000_000, day(11, 10));
    s.store.set_budget(202611, s.food, 100_000).unwrap();
    service::add_transfer(&mut s.store, s.bank, s.card, 200_000, day(11, 20), "", None).unwrap();
    s.entry(s.bank, None, 5_000, day(12, 1));
    s.entry(s.bank, None, -3_000, day(12, 2));
    s.entry(s.bank, Some(s.food), -120_000, day(12, 3));
    let view = budget_month(&s.store, 202612).unwrap();
    assert_eq!((view.to_budget, view.income), (702_000, 0));
    // Always the cash on hand: what is in categories plus what is still free.
    assert_eq!(view.cash, 682_000);
    assert_eq!(view.cash, s.store.account_balances().unwrap()[&s.bank]);
    // A transfer inside the budget moves nothing; one with a category is taken only from it.
    let cash = create_account(&mut s.store, "Cartera", false, None, day(12, 1), None).unwrap().id;
    service::add_transfer(&mut s.store, s.bank, cash, 50_000, day(12, 5), "", None).unwrap();
    service::add_transfer(&mut s.store, s.bank, s.card, 10_000, day(12, 5), "", Some(s.debts)).unwrap();
    assert_eq!(s.to_budget(), 702_000);
}

#[test]
fn card_purchases_show_beside_the_category_without_spending_it() {
    let s = seed();
    s.entry(s.card, Some(s.food), -214_100, day(12, 27));
    let view = budget_month(&s.store, 202612).unwrap();
    let food = view.groups.iter().flat_map(|g| &g.categories).find(|c| c.id == s.food).unwrap();
    assert_eq!((food.on_card, food.activity, food.available), (214_100, 0, 0));
}

#[test]
fn a_debt_asks_first_for_what_avoids_interest_then_for_the_rest_of_your_part() {
    let mut s = seed();
    s.entry(s.bank, Some(s.salary), 748_269, day(12, 1));
    s.entry(s.card, None, -273_450, day(12, 20));
    s.entry(s.card, None, -52_718, day(12, 26));
    set_help(&mut s.store, HelpFor::Account(s.card), Some((s.mom, Some(150_000)))).unwrap();
    let r = s.suggest();
    // 3,261.68 owed, 1,500 of them hers: only 1,761.68 is asked for, even if the statement is bigger.
    assert_eq!(parts(&r, s.debts), [("debt", 176_168)]);
    assert_eq!((r.pending, r.free, r.short), (176_168, 572_101, 0));
    assert_eq!(r.covered.iter().map(|c| (c.name.as_str(), c.who.as_str(), c.amount)).collect::<Vec<_>>(), [("Nu", "Mamá", 150_000)]);

    set_help(&mut s.store, HelpFor::Account(s.card), None).unwrap();
    let r = s.suggest();
    assert_eq!(parts(&r, s.debts), [("debt", 273_450), ("extra", 52_718)]);
    assert_eq!(r.debt_category, Some(s.debts));
    assert!(r.categories[0].parts[0].text.contains("5 de enero"), "{}", r.categories[0].parts[0].text);
    // Applied once, there is nothing left to suggest.
    s.apply();
    let again = s.suggest();
    assert!(again.categories.is_empty(), "{again:?}");
    assert_eq!((again.free, again.pending), (r.free, 0));
    // Paid with that category, the money set aside is the money used.
    service::add_transfer(&mut s.store, s.bank, s.card, 326_168, day(12, 27), "", Some(s.debts)).unwrap();
    assert_eq!((s.suggest().free, s.suggest().pending), (r.free, 0));
}

#[test]
fn with_little_money_the_urgent_things_go_first_and_the_gap_is_said() {
    let mut s = seed();
    s.entry(s.bank, Some(s.salary), 100_000, day(12, 1));
    s.entry(s.bank, Some(s.food), -10_000, day(12, 2));
    s.entry(s.card, None, -273_450, day(12, 20));
    save_schedule(&mut s.store, None, &bill("Luz", -30_000, Some(s.bank), Some(s.food), day(12, 30))).unwrap();
    let r = s.suggest();
    assert_eq!(parts(&r, s.food), [("overspent", 10_000), ("fixed", 30_000)]);
    assert_eq!(parts(&r, s.debts), [("debt", 60_000)]);
    assert_eq!((r.short, r.free), (213_450, -213_450));
    assert!(s.suggest().categories.iter().map(|c| c.after - c.before).sum::<Cents>() <= s.to_budget());
}

#[test]
fn payments_ask_only_for_your_part_and_the_card_ones_wait_for_the_card() {
    let mut s = seed();
    s.entry(s.bank, Some(s.salary), 1_000_000, day(12, 1));
    let shared = save_schedule(&mut s.store, None, &bill("Boleto", -180_200, None, Some(s.food), day(12, 30))).unwrap();
    set_help(&mut s.store, HelpFor::Schedule(shared), Some((s.mom, None))).unwrap();
    save_schedule(&mut s.store, None, &bill("Netflix", -20_000, Some(s.card), Some(s.food), day(12, 30))).unwrap();
    save_schedule(&mut s.store, None, &bill("Sin categoría", -7_000, Some(s.bank), None, day(12, 29))).unwrap();
    save_schedule(&mut s.store, None, &bill("Enero", -9_000, Some(s.bank), Some(s.food), day(12, 31).succ_opt().unwrap())).unwrap();
    let r = s.suggest();
    assert!(r.categories.is_empty(), "{:?}", r.categories);
    assert_eq!(r.unplaced.iter().map(|u| (u.name.as_str(), u.amount)).collect::<Vec<_>>(), [("Sin categoría", 7_000)]);
    assert_eq!((r.pending, r.free), (7_000, 993_000));
    assert_eq!(r.covered[0].amount, 180_200);
    // Money already in the category pays for it.
    save_schedule(&mut s.store, None, &bill("Gas", -5_000, Some(s.bank), Some(s.food), day(12, 30))).unwrap();
    s.store.set_budget(202612, s.food, 4_000).unwrap();
    let r = s.suggest();
    assert_eq!((parts(&r, s.food), r.categories[0].before, r.categories[0].after), (vec![("fixed", 1_000)], 4_000, 5_000));
}

#[test]
fn habits_come_from_whole_months_and_count_what_is_already_spent() {
    let s = seed();
    s.entry(s.bank, Some(s.salary), 1_000_000, day(11, 20));
    s.entry(s.bank, Some(s.food), -90_000, day(11, 21));
    // November started late: it says nothing about a normal month.
    let r = s.suggest();
    assert_eq!((r.history_months, r.categories.len()), (0, 0));

    let s = seed();
    s.entry(s.bank, Some(s.salary), 1_000_000, day(10, 2));
    s.entry(s.bank, Some(s.food), -60_000, day(10, 9));
    s.entry(s.bank, Some(s.food), -100_000, day(11, 9));
    s.entry(s.card, Some(s.food), -500_000, day(11, 9));
    s.store.set_budget(202610, s.food, 60_000).unwrap();
    s.store.set_budget(202611, s.food, 100_000).unwrap();
    s.store.set_budget(202612, s.food, 30_000).unwrap();
    s.entry(s.bank, Some(s.food), -30_000, day(12, 9));
    let r = s.suggest();
    assert_eq!(r.history_months, 2);
    // 800 in a usual month, 300 already spent.
    assert_eq!(parts(&r, s.food), [("usual", 50_000)]);
    // Habits are a plan, not something owed.
    assert_eq!(r.free, s.to_budget() - r.pending);
}

#[test]
fn what_family_owes_is_listed_and_never_counted() {
    let mut s = seed();
    s.entry(s.bank, Some(s.salary), 100_000, day(12, 1));
    add_family_charge(&mut s.store, s.mom, FamilyChargeDraft { date: day(12, 5), name: "H&M".into(), amount: 20_000, payment: FamilyPayment::Personal { account_id: s.bank }, split: None }).unwrap();
    let r = s.suggest();
    assert_eq!(r.receivable.iter().map(|c| (c.who.as_str(), c.amount)).collect::<Vec<_>>(), [("Mamá", 20_000)]);
    assert_eq!(r.free, 80_000);
}
