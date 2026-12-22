use chrono::NaiveDate;
use finanzas_core::{Account, Frequency, service::{self, FamilyChargeDraft, FamilyPayment, FamilySubscriptionDraft}, store::{EntryFilter, Store}};

#[test]
fn family_expenses_keep_one_personal_movement_and_no_external_ledger_effect() {
    let mut db = Store::open_in_memory().unwrap();
    let member = db.add_family_member("Mamá").unwrap();
    let other = db.add_family_member("Papá").unwrap();
    let external = db.add_family_card(member.id, "Tarjeta de mamá").unwrap();
    let other_card = db.add_family_card(other.id, "Tarjeta externa").unwrap();
    let account_id = db.insert_account(&Account {
        id: 0, name: "Mi tarjeta".into(), off_budget: false, closed: false, sort_order: 0.0,
    }).unwrap();
    let date = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
    let draft = |name: &str, amount, payment| FamilyChargeDraft { split: None, date, name: name.into(), amount, payment };
    let mine = service::add_family_charge(&mut db, member.id,
        draft("Netflix", 19_900, FamilyPayment::Personal { account_id })).unwrap();
    let hers = service::add_family_charge(&mut db, member.id,
        draft("Música", 9_900, FamilyPayment::External { card_id: external.id })).unwrap();

    let (ledger, count) = db.entries(&EntryFilter::default()).unwrap();
    assert_eq!(count, 1);
    assert_eq!(ledger.len(), 1);
    assert_eq!(Some(ledger[0].id), mine.entry_id);
    assert_eq!(ledger[0].amount, -19_900);
    assert_eq!(mine.payment_label, "Mi tarjeta");
    assert_eq!(hers.entry_id, None);
    assert_eq!(hers.payment_label, "Tarjeta de mamá");
    assert_eq!(db.account_balances().unwrap()[&account_id], -19_900);
    assert_eq!(service::spending_by_category(&db, date, date, true).unwrap().total, 19_900);
    assert_eq!(db.family_charges(member.id).unwrap(), [hers.clone(), mine.clone()]);
    assert!(db.family_charges(other.id).unwrap().is_empty());

    assert!(service::add_family_charge(&mut db, member.id,
        draft("Invalid", 500, FamilyPayment::External { card_id: other_card.id })).is_err());
    assert!(service::add_family_charge(&mut db, 999,
        draft("Invalid", 500, FamilyPayment::Personal { account_id })).is_err());
    assert_eq!(db.family_charges(member.id).unwrap(), [hers, mine]);
    assert_eq!(db.entries(&EntryFilter::default()).unwrap(), (ledger, count));
    assert_eq!(db.account_balances().unwrap()[&account_id], -19_900);
}

#[test]
fn family_card_edit_keeps_identity_and_history_and_is_member_scoped() {
    let mut db = Store::open_in_memory().unwrap();
    let member = db.add_family_member("Mamá").unwrap();
    let other = db.add_family_member("Papá").unwrap();
    let card = db.add_family_card(member.id, "Tarjeta antigua").unwrap();
    let date = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
    let charge = service::add_family_charge(&mut db, member.id, FamilyChargeDraft { split: None,
        date, name: "Compra anterior".into(), amount: 1_000,
        payment: FamilyPayment::External { card_id: card.id },
    }).unwrap();

    let updated = service::update_family_card(&mut db, member.id, card.id, "  Banco  ", Some("0042"))
        .unwrap();
    assert_eq!((updated.id, updated.member_id, updated.alias.as_str(), updated.last_four.as_deref()),
        (card.id, member.id, "Banco", Some("0042")));
    assert_eq!(db.family_cards(member.id).unwrap(), vec![updated]);
    assert_eq!(db.family_charges(member.id).unwrap()[0].id, charge.id);

    assert!(service::update_family_card(&mut db, other.id, card.id, "Banco", Some("0042")).is_err());
    assert!(service::update_family_card(&mut db, member.id, card.id, "Banco", Some("42x2")).is_err());
    assert!(service::update_family_card(&mut db, member.id, card.id, "Banco", Some("12345")).is_err());
    assert_eq!(db.family_cards(member.id).unwrap()[0].last_four.as_deref(), Some("0042"));
}

#[test]
fn recurring_family_charges_share_advancement_without_external_ledger_entries() {
    let mut db = Store::open_in_memory().unwrap();
    let member = db.add_family_member("Mamá").unwrap();
    let card = db.add_family_card(member.id, "Tarjeta de mamá").unwrap();
    let account_id = db.insert_account(&Account {
        id: 0, name: "Mi tarjeta".into(), off_budget: false, closed: false, sort_order: 0.0,
    }).unwrap();
    let date = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
    let next = NaiveDate::from_ymd_opt(2027, 1, 15).unwrap();
    let draft = |name: &str, payment, auto_post| FamilySubscriptionDraft { split: None,
        name: name.into(), amount: 19_900, payment, start: date, frequency: Frequency::Monthly, auto_post,
    };
    let personal = service::add_family_subscription(&mut db, member.id,
        draft("Netflix", FamilyPayment::Personal { account_id }, false)).unwrap();
    let external = service::add_family_subscription(&mut db, member.id,
        draft("Música", FamilyPayment::External { card_id: card.id }, true)).unwrap();
    let subscriptions = service::family_subscriptions(&db, member.id).unwrap();
    assert_eq!(subscriptions.len(), 2);
    assert!(subscriptions.iter().all(|s| s.next_date == Some(date)));
    assert_eq!(subscriptions.iter().find(|s| s.id == external).unwrap().payment_label, "Tarjeta de mamá");
    let upcoming = service::upcoming(&db, date, 1).unwrap();
    assert!(!upcoming.iter().any(|s| s.schedule_id == external));
    assert_eq!(upcoming.iter().find(|s| s.schedule_id == personal).unwrap().family_member_id, Some(member.id));
    assert!(service::post_schedule(&mut db, external, date).is_err());
    assert!(db.family_charges(member.id).unwrap().is_empty());

    let entry = service::post_schedule(&mut db, personal, date).unwrap();
    assert_eq!(service::auto_post_due(&mut db, date).unwrap(), 1);
    assert_eq!(service::auto_post_due(&mut db, date).unwrap(), 0);
    let charges = db.family_charges(member.id).unwrap();
    assert_eq!(charges.len(), 2);
    assert!(charges.iter().any(|charge| charge.entry_id == Some(entry.id)));
    assert!(charges.iter().any(|charge| charge.entry_id.is_none() && charge.payment_label == "Tarjeta de mamá"));
    assert_eq!(db.entries(&EntryFilter::default()).unwrap().1, 1);
    assert_eq!(db.account_balances().unwrap()[&account_id], -19_900);
    assert!(service::family_subscriptions(&db, member.id).unwrap().iter().all(|s| s.next_date == Some(next)));
    let external_charge = service::post_family_subscription(&mut db, member.id, external).unwrap();
    assert_eq!((external_charge.date, external_charge.entry_id), (next, None));
    assert_eq!(db.entries(&EntryFilter::default()).unwrap().1, 1);

    assert!(service::stop_family_subscription(&mut db, 999, external).is_err());
    service::stop_family_subscription(&mut db, member.id, external).unwrap();
    let stopped = service::family_subscriptions(&db, member.id).unwrap().into_iter().find(|s| s.id == external).unwrap();
    assert_eq!(stopped.next_date, None);
    assert!(!stopped.auto_post);
    assert_eq!(service::auto_post_due(&mut db, NaiveDate::from_ymd_opt(2027, 2, 15).unwrap()).unwrap(), 0);
    assert_eq!(db.family_charges(member.id).unwrap().len(), 3);
    assert_eq!(db.entries(&EntryFilter::default()).unwrap().1, 1);
}

#[test]
fn deleted_family_account_does_not_block_other_automatic_payments() {
    let mut db = Store::open_in_memory().unwrap();
    let member = db.add_family_member("Mamá").unwrap();
    let account = Account { id: 0, name: "Tarjeta eliminada".into(), off_budget: false, closed: false, sort_order: 0.0 };
    let removed = db.insert_account(&account).unwrap();
    let active = db.insert_account(&Account { name: "Otra tarjeta".into(), ..account }).unwrap();
    let date = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
    service::add_family_subscription(&mut db, member.id, FamilySubscriptionDraft { split: None,
        name: "Plan familiar".into(), amount: 1_000, payment: FamilyPayment::Personal { account_id: removed },
        start: date, frequency: Frequency::Monthly, auto_post: true,
    }).unwrap();
    service::save_schedule(&mut db, None, &service::ScheduleDraft {
        name: "Pago normal".into(), amount: -2_000, account_id: Some(active), category_id: None, payee: "".into(),
        frequency: Frequency::Monthly, interval: 1, start: date, skip_weekend: false, auto_post: true, once: None,
    }).unwrap();
    db.delete_account(removed).unwrap();

    assert_eq!(service::auto_post_due(&mut db, date).unwrap(), 1);
    assert_eq!(service::auto_post_due(&mut db, date).unwrap(), 0);
    assert_eq!(db.entries(&EntryFilter::default()).unwrap().1, 1);
    assert_eq!(db.account_balances().unwrap()[&active], -2_000);
    assert!(db.family_charges(member.id).unwrap().is_empty());
    assert_eq!(service::family_subscriptions(&db, member.id).unwrap()[0].next_date, None);
}

#[test]
fn family_subscription_edit_and_delete_preserve_charges_and_stopped_state() {
    let mut db = Store::open_in_memory().unwrap();
    let member = db.add_family_member("Mamá").unwrap();
    let other = db.add_family_member("Papá").unwrap();
    let card = db.add_family_card(member.id, "Tarjeta externa").unwrap();
    let other_card = db.add_family_card(other.id, "Otra tarjeta").unwrap();
    let account_id = db.insert_account(&Account {
        id: 0, name: "Cuenta personal".into(), off_budget: false, closed: false, sort_order: 0.0,
    }).unwrap();
    let date = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
    let draft = |name: &str, payment, auto_post| FamilySubscriptionDraft { split: None,
        name: name.into(), amount: 19_900, payment, start: date, frequency: Frequency::Monthly, auto_post,
    };
    let active = service::add_family_subscription(&mut db, member.id,
        draft("Netflix", FamilyPayment::Personal { account_id }, true)).unwrap();
    let stopped = service::add_family_subscription(&mut db, member.id,
        draft("HBO", FamilyPayment::External { card_id: card.id }, true)).unwrap();
    let posted = service::post_family_subscription(&mut db, member.id, active).unwrap();

    service::update_family_subscription(&mut db, member.id, active,
        FamilySubscriptionDraft { split: None, name: "  Amazon  ".into(), amount: 24_900,
            payment: FamilyPayment::External { card_id: card.id }, start: date,
            frequency: Frequency::Yearly, auto_post: false }).unwrap();
    service::stop_family_subscription(&mut db, member.id, stopped).unwrap();
    service::update_family_subscription(&mut db, member.id, stopped,
        draft("HBO Max", FamilyPayment::External { card_id: card.id }, true)).unwrap();

    let subscriptions = service::family_subscriptions(&db, member.id).unwrap();
    let edited = subscriptions.iter().find(|s| s.id == active).unwrap();
    assert!(edited.active);
    assert_eq!(edited.next_date, NaiveDate::from_ymd_opt(2027, 12, 15));
    assert_eq!((edited.name.as_str(), edited.amount, edited.payment_label.as_str(), edited.frequency, edited.auto_post),
        ("Amazon", 24_900, "Tarjeta externa", Some(Frequency::Yearly), false));
    let edited_stopped = subscriptions.iter().find(|s| s.id == stopped).unwrap();
    assert_eq!(edited_stopped.name, "HBO Max");
    assert_eq!(edited_stopped.next_date, None);
    assert!(!edited_stopped.auto_post);

    assert!(service::update_family_subscription(&mut db, other.id, active,
        draft("Invalid", FamilyPayment::External { card_id: other_card.id }, false)).is_err());
    assert!(service::update_family_subscription(&mut db, member.id, active,
        draft("Invalid", FamilyPayment::External { card_id: other_card.id }, false)).is_err());

    service::delete_family_subscription(&mut db, member.id, active).unwrap();
    assert!(service::delete_family_subscription(&mut db, other.id, stopped).is_err());
    assert_eq!(db.family_charges(member.id).unwrap().iter().map(|charge| charge.id).collect::<Vec<_>>(), vec![posted.id]);
    assert_eq!(db.get_entry(posted.entry_id.unwrap()).unwrap().unwrap().id, posted.entry_id.unwrap());
    assert_eq!(service::family_subscriptions(&db, member.id).unwrap().iter().map(|s| s.id).collect::<Vec<_>>(), vec![stopped]);
}

#[test]
fn family_card_delete_is_member_scoped_and_keeps_history() {
    let mut db = Store::open_in_memory().unwrap();
    let member = db.add_family_member("Mamá").unwrap();
    let other = db.add_family_member("Papá").unwrap();
    let used = db.add_family_card(member.id, "Con historial").unwrap();
    let unused = db.add_family_card(member.id, "Sin historial").unwrap();
    let date = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
    service::add_family_charge(&mut db, member.id, FamilyChargeDraft { split: None,
        date, name: "Compra".into(), amount: 1_000,
        payment: FamilyPayment::External { card_id: used.id },
    }).unwrap();

    assert!(service::delete_family_card(&mut db, other.id, unused.id).is_err());
    assert_eq!(service::delete_family_card(&mut db, member.id, used.id).unwrap_err().to_string(),
        "Esta tarjeta tiene cargos o suscripciones; no se puede eliminar.");
    service::delete_family_card(&mut db, member.id, unused.id).unwrap();
    assert_eq!(db.family_cards(member.id).unwrap(), vec![used]);
    assert_eq!(db.family_charges(member.id).unwrap().len(), 1);
}
