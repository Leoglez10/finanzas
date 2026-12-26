use finanzas_core::{service, store::Store};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest";

#[test]
fn an_image_is_kept_by_name_replaced_and_removed() {
    let db = Store::open_in_memory().unwrap();
    service::set_logo(&db, " Café Ártico ", Some(PNG)).unwrap();
    service::set_logo(&db, "CAFE ARTICO", Some(b"<svg xmlns='x'/>")).unwrap();
    let all = service::logos(&db).unwrap();
    assert_eq!(all.len(), 1);
    assert!(all["cafe artico"].starts_with("data:image/svg+xml;base64,"));
    assert!(service::set_logo(&db, "X", Some(b"<html>")).is_err());
    assert!(service::set_logo(&db, "X", Some(&vec![0; 512 * 1024 + 1])).is_err());
    assert!(service::set_logo(&db, "  ", Some(PNG)).is_err());
    service::set_logo(&db, "café ártico", None).unwrap();
    assert!(service::logos(&db).unwrap().is_empty());
}

#[test]
fn only_https_links_are_downloaded() {
    for bad in ["http://example.com/a.png", "file:///etc/passwd", "-o/tmp/x", "https://a b", ""] {
        assert!(service::download_image(bad).unwrap_err().to_string().contains("https://"), "{bad}");
    }
}
