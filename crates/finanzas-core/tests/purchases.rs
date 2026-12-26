//! What was bought and in which online shop, kept beside the movement.
use chrono::NaiveDate;
use finanzas_core::{service::{self, EntryChanges, NewEntry}, store::{EntryFilter, Store}, Shop};

fn day(d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(2026, 12, d).unwrap() }
fn seed() -> (Store, i64) {
    let mut db = Store::open_in_memory().unwrap();
    let card = service::create_account(&mut db, "Nu", false, None, day(1), None).unwrap().id;
    (db, card)
}
fn bought(card: i64, payee: &str, product: &str, shop: Option<Shop>) -> NewEntry {
    NewEntry { date: day(25), amount: -31_900, account_id: card, payee: Some(payee.into()), category_id: None, notes: "regalo".into(), cleared: true, product: product.into(), shop }
}

#[test]
fn a_purchase_keeps_its_product_and_shop() {
    let (db, card) = seed();
    let row = service::add_entry(&db, bought(card, "Philips", "  OneBlade, 2 cuchillas ", Some(Shop::Online))).unwrap();
    assert_eq!((row.product.as_str(), row.shop, row.shown_shop, row.notes.as_str()), ("OneBlade, 2 cuchillas", Some(Shop::Online), Some(Shop::Online), "regalo"));
    // Changing something else leaves them alone.
    let row = service::update_entry(&db, row.id, EntryChanges { amount: Some(-100), ..Default::default() }).unwrap();
    assert_eq!((row.product.as_str(), row.shop), ("OneBlade, 2 cuchillas", Some(Shop::Online)));
    // One can change without the other, and both can be cleared.
    let row = service::update_entry(&db, row.id, EntryChanges { shop: Some(Some(Shop::Amazon)), ..Default::default() }).unwrap();
    assert_eq!((row.product.as_str(), row.shop), ("OneBlade, 2 cuchillas", Some(Shop::Amazon)));
    let row = service::update_entry(&db, row.id, EntryChanges { product: Some(String::new()), shop: Some(None), ..Default::default() }).unwrap();
    assert_eq!((row.product.as_str(), row.shop, row.shown_shop), ("", None, None));
}

#[test]
fn known_shops_are_recognised_by_the_merchant_name() {
    let (db, card) = seed();
    for (payee, shown) in [("Amazon", Some(Shop::Amazon)), ("AMZN Mktp MX", Some(Shop::Amazon)), ("Mercado Libre", Some(Shop::MercadoLibre)), ("MERCADOLIBRE*2 PROD", Some(Shop::MercadoLibre)),
        ("Merpago*Ulanimx", None), ("Mercado San Juan", None), ("Amazonas Café", None), ("Oxxo", None)] {
        let row = service::add_entry(&db, bought(card, payee, "", None)).unwrap();
        assert_eq!((row.shop, row.shown_shop), (None, shown), "{payee}");
    }
}

#[test]
fn the_product_is_searched_exported_and_removed_with_its_movement() {
    let (db, card) = seed();
    let row = service::add_entry(&db, bought(card, "Amazon", "=Cuchillas", None)).unwrap();
    service::add_entry(&db, bought(card, "Oxxo", "", None)).unwrap();
    let found = db.entries(&EntryFilter { search: Some("cuchíllas".into()), ..Default::default() }).unwrap();
    assert_eq!((found.1, found.0[0].id), (1, row.id));
    let csv = service::export_csv(&db).unwrap();
    assert!(csv.starts_with("Fecha,Cuenta,Comercio,Categoría,Nota,Monto,Transferencia,Producto,Tienda\n"), "{csv}");
    assert!(csv.contains("2026-12-25,Nu,Amazon,,regalo,-319.00,,'=Cuchillas,Amazon\n"), "{csv}");
    service::delete_entry(&db, row.id).unwrap();
    assert_eq!(db.entries(&EntryFilter::default()).unwrap().1, 1);
}

#[test]
fn a_transfer_has_no_product() {
    let (mut db, card) = seed();
    let bank = service::create_account(&mut db, "Banco", false, None, day(1), None).unwrap().id;
    let (out, _) = service::add_transfer(&mut db, bank, card, 100, day(2), "", None).unwrap();
    assert!(service::update_entry(&db, out.id, EntryChanges { product: Some("Algo".into()), ..Default::default() }).is_err());
    assert!(service::update_entry(&db, out.id, EntryChanges { shop: Some(Some(Shop::Amazon)), ..Default::default() }).is_err());
    // The app sends the empty ones back when it changes the date.
    assert!(service::update_entry(&db, out.id, EntryChanges { product: Some(String::new()), shop: Some(None), ..Default::default() }).is_ok());
}

#[test]
fn a_database_from_0_17_keeps_its_movements() {
    let path = std::env::temp_dir().join(format!("finanzas-purchase-{}.db", std::process::id()));
    let mut db = Store::open(&path).unwrap();
    let card = service::create_account(&mut db, "Nu", false, None, day(1), None).unwrap().id;
    let before = service::add_entry(&db, bought(card, "Amazon", "", None)).unwrap();
    drop(db);
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute_batch("DROP TABLE entry_purchase; PRAGMA user_version = 15;").unwrap();
    drop(conn);
    let db = Store::open(&path).unwrap();
    assert_eq!(db.entry_row(before.id).unwrap().unwrap(), before);
    let row = service::update_entry(&db, before.id, EntryChanges { product: Some("Cuchillas".into()), ..Default::default() }).unwrap();
    assert_eq!((row.product.as_str(), row.notes.as_str(), row.amount), ("Cuchillas", "regalo", -31_900));
    drop(db);
    for end in ["", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{}{end}", path.display())); }
}
