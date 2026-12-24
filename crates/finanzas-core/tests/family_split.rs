use chrono::NaiveDate;
use finanzas_core::{Category, CategoryGroup, Account, Frequency, Id, service::{self, ChargeEdit, FamilyChargeDraft, FamilyPayment, FamilySubscriptionDraft, Split}, store::{EntryFilter, FamilyShare, Store}};

struct Home { db: Store, mom: Id, brother: Id, cash: Id, account: Id, gym: Id, salary: Id }

fn day(m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(2026, m, d).unwrap() }

fn home() -> Home {
    let mut db = Store::open_in_memory().unwrap();
    let mom = db.add_family_member("Mamá").unwrap().id;
    let brother = db.add_family_member("Hermano").unwrap().id;
    let cash = service::add_family_cash(&mut db, mom, "Cartera Mamá").unwrap().id;
    let account = db.insert_account(&Account { id: 0, name: "Cartera".into(), off_budget: false, closed: false, sort_order: 0.0 }).unwrap();
    let category = |name: &str, is_income| {
        let group = db.insert_category_group(&CategoryGroup { id: 0, name: name.into(), is_income, sort_order: 0.0 }).unwrap();
        db.insert_category(&Category { id: 0, name: name.into(), hidden: false, sort_order: 0.0, group_id: Some(group) }).unwrap()
    };
    let (gym, salary) = (category("Salud", false), category("Sueldo", true));
    Home { db, mom, brother, cash, account, gym, salary }
}

impl Home {
    fn half(&self) -> Split {
        Split { category_id: Some(self.gym), shares: vec![FamilyShare { member_id: None, amount: 55_000 }, FamilyShare { member_id: Some(self.brother), amount: 55_000 }] }
    }
    fn gym(&self, split: Option<Split>) -> FamilySubscriptionDraft {
        FamilySubscriptionDraft { name: "Gym".into(), amount: 110_000, payment: FamilyPayment::External { card_id: self.cash }, start: day(12, 15),
            frequency: Frequency::Monthly, auto_post: false, split }
    }
    fn charge(&mut self, split: Option<Split>) -> service::Result<finanzas_core::store::FamilyCharge> {
        service::add_family_charge(&mut self.db, self.mom, FamilyChargeDraft { date: day(12, 15), name: "Gym".into(), amount: 110_000,
            payment: FamilyPayment::External { card_id: self.cash }, split })
    }
}

#[test]
fn a_recorded_charge_copies_the_split_and_never_touches_your_money() {
    let mut h = home();
    let draft = h.gym(Some(h.half()));
    let id = service::add_family_subscription(&mut h.db, h.mom, draft).unwrap();
    let saved = service::family_subscriptions(&h.db, h.mom).unwrap().remove(0);
    assert_eq!((saved.category_id, saved.shares), (Some(h.gym), h.half().shares));

    let charge = service::post_family_subscription(&mut h.db, h.mom, id).unwrap();
    assert_eq!((charge.amount, charge.category_id, charge.shares.clone(), charge.payment_label.as_str()), (110_000, Some(h.gym), h.half().shares, "Cartera Mamá"));
    assert_eq!(h.db.entries(&EntryFilter::default()).unwrap().1, 0);
    assert_eq!(h.db.account_balances().unwrap().get(&h.account).copied().unwrap_or(0), 0);
    let charges = h.db.family_charges(h.mom).unwrap();
    assert_eq!(service::family_owed(&charges), 0, "nobody owes anybody");
    assert_eq!(charges, [charge]);

    let theirs = service::family_covered(&h.db, h.brother).unwrap();
    assert_eq!(theirs.iter().map(|c| (c.name.as_str(), c.payer.as_str(), c.amount, c.total, c.subscription)).collect::<Vec<_>>(),
        [("Gym", "Mamá", 55_000, 110_000, true), ("Gym", "Mamá", 55_000, 110_000, false)]);
}

#[test]
fn reports_and_subscriptions_keep_covered_apart_from_your_pocket() {
    let mut h = home();
    let draft = h.gym(Some(h.half()));
    let id = service::add_family_subscription(&mut h.db, h.mom, draft).unwrap();
    service::post_family_subscription(&mut h.db, h.mom, id).unwrap();

    let sub = service::subscriptions(&h.db).unwrap().remove(0);
    assert_eq!((sub.amount, sub.covered, sub.covered_monthly, sub.mine, sub.member_id, sub.member.as_deref()), (110_000, 55_000, 55_000, false, Some(h.mom), Some("Mamá")));

    let report = service::report(&h.db, day(12, 20)).unwrap();
    let month = report.months.last().unwrap();
    assert_eq!((month.spending, month.covered), (0, 55_000));
    assert_eq!(report.covered_by.iter().map(|c| (c.name.as_str(), c.amount)).collect::<Vec<_>>(), [("Mamá", 55_000)]);
    let c = &report.categories[0];
    assert_eq!((c.name.as_str(), c.current, c.covered, c.previous, c.previous_covered), ("Salud", 0, 55_000, 0, 0));
    let next = service::report(&h.db, NaiveDate::from_ymd_opt(2027, 1, 5).unwrap()).unwrap();
    assert_eq!((next.categories[0].covered, next.categories[0].previous_covered), (0, 55_000));
}

#[test]
fn what_is_not_split_belongs_to_the_payer() {
    let mut h = home();
    let charge = h.charge(None).unwrap();
    assert!(charge.shares.is_empty() && charge.category_id.is_none());
    assert_eq!(service::report(&h.db, day(12, 20)).unwrap().months.last().unwrap().covered, 0);
    assert!(service::family_covered(&h.db, h.brother).unwrap().is_empty());
}

#[test]
fn a_split_that_does_not_add_up_is_refused_whole() {
    let mut h = home();
    let share = |member_id, amount| FamilyShare { member_id, amount };
    let (mom, brother) = (h.mom, h.brother);
    for shares in [
        vec![share(None, 60_000), share(Some(brother), 60_000)],
        vec![share(None, 0)], vec![share(None, -100)],
        vec![share(None, i64::MAX), share(Some(brother), i64::MAX)],
        vec![share(None, 100), share(None, 100)],
        vec![share(Some(mom), 100)], vec![share(Some(999), 100)],
    ] { assert!(h.charge(Some(Split { category_id: None, shares: shares.clone() })).is_err(), "{shares:?}"); }
    for category in [h.salary, 999] { assert!(h.charge(Some(Split { category_id: Some(category), shares: vec![] })).is_err()); }
    let own = FamilyChargeDraft { date: day(12, 15), name: "Gym".into(), amount: 110_000, payment: FamilyPayment::Personal { account_id: h.account }, split: Some(h.half()) };
    assert!(service::add_family_charge(&mut h.db, h.mom, own).is_err(), "splits are for what a family member pays");
    assert!(h.db.family_charges(h.mom).unwrap().is_empty());
    assert_eq!(h.db.entries(&EntryFilter::default()).unwrap().1, 0);
}

#[test]
fn an_edit_without_a_split_keeps_it_and_with_one_replaces_it() {
    let mut h = home();
    let charge = h.charge(Some(h.half())).unwrap();
    let edit = |amount, split| ChargeEdit { date: day(12, 16), name: "Gimnasio".into(), amount, split };
    let kept = service::update_family_charge(&mut h.db, h.mom, charge.id, edit(120_000, None)).unwrap();
    assert_eq!((kept.amount, kept.category_id, kept.shares), (120_000, Some(h.gym), h.half().shares));
    assert!(service::update_family_charge(&mut h.db, h.mom, charge.id, edit(100_000, None)).is_err(), "the kept split no longer fits");
    assert_eq!(h.db.family_charges(h.mom).unwrap()[0].amount, 120_000);
    let cleared = service::update_family_charge(&mut h.db, h.mom, charge.id, edit(100_000, Some(Split::default()))).unwrap();
    assert!(cleared.shares.is_empty() && cleared.category_id.is_none());

    let draft = h.gym(Some(h.half()));
    let id = service::add_family_subscription(&mut h.db, h.mom, draft).unwrap();
    let draft = h.gym(None);
    service::update_family_subscription(&mut h.db, h.mom, id, draft).unwrap();
    assert_eq!(service::family_subscriptions(&h.db, h.mom).unwrap()[0].shares, h.half().shares);
    let draft = FamilySubscriptionDraft { payment: FamilyPayment::Personal { account_id: h.account }, ..h.gym(None) };
    service::update_family_subscription(&mut h.db, h.mom, id, draft).unwrap();
    let own = service::family_subscriptions(&h.db, h.mom).unwrap().remove(0);
    assert!(own.shares.is_empty() && own.category_id.is_none(), "paying it yourself drops the split");
}

#[test]
fn cash_has_no_digits_and_a_member_in_a_split_cannot_be_deleted() {
    let mut h = home();
    let cards = h.db.family_cards(h.mom).unwrap();
    assert!(cards[0].cash);
    assert!(!service::add_family_card(&mut h.db, h.mom, "Visa", Some("0042")).unwrap().cash);
    assert!(service::update_family_card(&mut h.db, h.mom, h.cash, "Cartera", Some("0042")).is_err());
    assert!(service::update_family_card(&mut h.db, h.mom, h.cash, "Efectivo", None).unwrap().cash);

    let charge = h.charge(Some(h.half())).unwrap();
    assert!(service::delete_family_member(&h.db, h.brother).is_err());
    service::delete_family_charge(&mut h.db, h.mom, charge.id).unwrap();
    service::delete_family_member(&h.db, h.brother).unwrap();
}

#[test]
fn the_calendar_shows_everything_family_members_pay() {
    let mut h = home();
    let mut theirs = h.gym(None);
    theirs.name = "HBO".into();
    service::add_family_subscription(&mut h.db, h.mom, theirs).unwrap();
    let draft = h.gym(Some(h.half()));
    let id = service::add_family_subscription(&mut h.db, h.mom, draft).unwrap();
    let january = NaiveDate::from_ymd_opt(2027, 1, 5).unwrap();
    let events = service::calendar(&h.db, january, january).unwrap();
    let got: Vec<_> = events.iter().map(|e| (e.date, e.kind, e.name.as_str(), e.amount, e.payer.as_deref())).collect();
    let on = NaiveDate::from_ymd_opt(2027, 1, 15).unwrap();
    assert_eq!(got, [(on, "family", "Gym", Some(110_000), Some("Mamá")), (on, "family", "HBO", Some(110_000), Some("Mamá"))]);
    assert!(service::upcoming(&h.db, day(12, 10), 60).unwrap().is_empty(), "it never leaves your accounts");

    service::stop_family_subscription(&mut h.db, h.mom, id).unwrap();
    assert_eq!(service::calendar(&h.db, january, january).unwrap().iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["HBO"]);
}
