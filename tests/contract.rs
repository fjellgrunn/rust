use fjell::*;
use serde_json::{Value, json};
use std::time::Duration;

fn rows() -> Vec<Item> {
    loads(include_str!("../fixtures/items.json")).unwrap()
}
fn route() -> Result<Route> {
    Route::new(vec![
        Segment::new("accounts", "account", IdType::Text)?,
        Segment::new("statements", "statement", IdType::Text)?,
        Segment::new("entries", "entry", IdType::Number)?,
    ])
}

#[test]
fn key_corpus() -> Result<()> {
    let corpus: Value = serde_json::from_str(include_str!("../fixtures/keys.json")).unwrap();
    for case in corpus["valid"].as_array().unwrap() {
        let k = Key::from_value(&case["key"])?;
        assert_eq!(k.token(), case["token"]);
        assert_eq!(json!(k), case["key"]);
        if let Some(parent) = k.parent() {
            assert_eq!(parent.child(k.kt(), k.pk().clone())?, k);
        }
    }
    for case in corpus["invalid"].as_array().unwrap() {
        assert!(Key::from_value(case).is_err(), "{case}");
    }
    let mut key = Key::new("a", 0)?;
    for _ in 0..5 {
        key = key.child("b", 0)?;
    }
    assert!(key.child("c", 1).is_err());
    assert_ne!(Key::new("a", 0)?, Key::new("a", "0")?);
    Ok(())
}

#[test]
fn document_contract() -> Result<()> {
    let items = rows();
    assert_eq!(loads(&dumps(&items)?)?, items);
    let row = &items[2];
    assert_eq!(row.reference("merchant")?.as_ref(), Some(items[4].key()));
    assert_eq!(row.reference("missing")?, None);
    for data in ["{}", "[1]", "null", "[", "[{}]"] {
        assert!(loads(data).is_err());
    }
    assert!(dumps(&[row.clone(), row.clone()]).is_err());
    assert!(loads(&format!("[{},{}]", row.to_json(), row.to_json())).is_err());
    assert!(Item::from_json(&row.to_json().replacen("\"pk\":0", "\"pk\":3,\"pk\":0", 1)).is_err());
    for at in [
        Value::Null,
        json!("2026-02-30T04:00:00.000Z"),
        json!("2026-11-01T24:00:00.000Z"),
        json!("2026-11-01T00:00:60.000Z"),
    ] {
        let mut data = row.data().clone();
        data["events"]["created"]["at"] = at;
        assert!(Item::new(data).is_err());
    }
    assert!(row.with_field("key", json!({})).is_err());
    assert!(row.with_field("refs", json!({"shop":{}})).is_err());
    assert!(row.with_field("aggs", json!({"shops":[{}]})).is_err());
    assert!(row.with_field("cost", json!(9007199254740992u64)).is_err());
    assert_eq!(
        row.with_field("aggs", json!({"shops":[{"key":items[4].key()}]}))?
            .key(),
        row.key()
    );
    Ok(())
}

fn crud(store: &mut dyn Store) -> Result<()> {
    let items = rows();
    let mut from = MemoryStore::from_items(&items)?;
    for item in &items {
        let key = item.key();
        assert_eq!(store.get(key)?, None);
        assert!(copy_verified(&mut from, store, key)?);
        assert!(!copy_verified(&mut from, store, key)?);
        let changed = item.with_field("revision", json!(2))?;
        assert!(matches!(store.create(&changed), Err(Error::Duplicate)));
        assert_eq!(store.get(key)?.as_ref(), Some(item));
        store.replace(item, &changed)?;
        assert!(matches!(store.replace(item, item), Err(Error::Conflict)));
        assert!(matches!(store.remove(item), Err(Error::Conflict)));
        assert!(matches!(
            copy_verified(&mut from, store, key),
            Err(Error::Conflict)
        ));
        assert_eq!(store.get(key)?.as_ref(), Some(&changed));
        store.remove(&changed)?;
        assert_eq!(store.get(key)?, None);
        assert_eq!(from.get(key)?.as_ref(), Some(item));
    }
    assert!(matches!(
        store.replace(&items[2], &items[3]),
        Err(Error::Invalid(_))
    ));
    Ok(())
}

fn lists(store: &mut dyn Collection) -> Result<()> {
    let items = rows();
    for item in &items {
        store.create(item)?;
    }
    assert_eq!(store.children("account", None, 1, 0)?, items[..1]);
    assert_eq!(
        store.children("entry", Some(items[1].key()), 1, 1)?,
        items[3..4]
    );
    assert!(store.children("entry", None, 10, 0)?.is_empty());
    assert!(store.children("entry", None, 0, 0).is_err());
    let foreign = Key::new("account", "acct-8")?.child("statement", "2026-11")?;
    assert!(store.children("entry", Some(&foreign), 10, 0)?.is_empty());
    Ok(())
}

#[test]
fn memory_and_cached_replica() -> Result<()> {
    let mut mem = MemoryStore::default();
    crud(&mut mem)?;
    crud(&mut Cache::new(&mut mem, Duration::from_secs(30), 1)?)?;
    lists(&mut mem)
}

#[test]
fn portable_files_and_collision() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut files = FileStore::new(dir.path())?;
    crud(&mut files)?;
    let path = dir.path().join("entries.json");
    save_snapshot(&path, &rows())?;
    assert!(matches!(save_snapshot(&path, &[]), Err(Error::Duplicate)));
    assert_eq!(loads(&std::fs::read_to_string(&path)?)?, rows());
    let wrong = &rows()[0];
    let item = &rows()[2];
    std::fs::write(files.path(item.key()), wrong.to_json())?;
    assert!(files.get(item.key()).is_err());
    Ok(())
}

#[test]
fn concurrent_creates_keep_one_winner() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut files = FileStore::new(dir.path())?;
    let entry = &rows()[2];
    let mut workers = vec![];
    for i in 0..8 {
        let item = entry.with_field("revision", json!(i))?;
        let mut other = FileStore::new(dir.path())?;
        workers.push(std::thread::spawn(move || {
            other.create(&item).map(|()| item)
        }));
    }
    let mut winners = vec![];
    for worker in workers {
        match worker.join().unwrap() {
            Ok(item) => winners.push(item),
            Err(Error::Duplicate) => {}
            Err(e) => return Err(e),
        }
    }
    assert_eq!(winners.len(), 1);
    assert_eq!(files.get(entry.key())?, winners.pop());
    Ok(())
}

#[test]
fn paths_are_root_first_and_typed() -> Result<()> {
    let r = route()?;
    let entry = rows()[2].key().clone();
    let path = "/accounts/acct-7/statements/2026-11/entries/0";
    assert_eq!(r.path(&entry)?, path);
    assert_eq!(r.parse(path)?, entry);
    for suffix in ["-0", "00", "+1", "1.0", "1/2", "%2f", "9007199254740992"] {
        assert!(
            r.parse(&format!("{}{suffix}", &path[..path.len() - 1]))
                .is_err()
        );
    }
    assert!(
        r.path(&entry.parent().unwrap().child("entry", "0")?)
            .is_err()
    );
    assert!(r.parse("/accounts/x").is_err());
    Ok(())
}

#[test]
fn endpoint_protects_projected_data_and_rechecks_identity() -> Result<()> {
    let items = rows();
    let key = items[2].key();
    let mut raw = items[2].data().clone();
    raw["events"]["created"]["by"] = json!(items[0].key());
    raw["refs"]["merchant"]["internal"] = json!("secret");
    let endpoint_data = MemoryStore::from_items(&[Item::new(raw)?])?;
    let mut reg = Registry::default();
    reg.register(&["entry", "statement", "account"], endpoint_data)?;
    assert!(
        reg.register(&["entry", "statement", "account"], MemoryStore::default())
            .is_err()
    );
    assert!(reg.get(items[0].key()).is_err());
    let r = route()?;
    let path = r.path(key)?;
    let mut endpoint = Endpoint::new(
        r.clone(),
        reg,
        |k| k == key,
        &["amountMinor", "currency"],
        &["merchant"],
    )?;
    assert_eq!(endpoint.get("bad")?.status, 400);
    assert_eq!(endpoint.get(&path.replace("acct-7", "acct-8"))?.status, 404);
    let client = Client::new(r.clone(), |url| endpoint.get(url));
    let mut cache = Cache::new(client, Duration::from_secs(5), 1)?;
    let result = cache.get(key)?.unwrap();
    assert!(result.reference("merchant")?.is_none());
    assert!(result.data()["events"]["created"].get("by").is_none());
    assert!(result.data().get("category").is_none());
    assert_eq!(result.data()["amountMinor"], -1250);
    assert_eq!(cache.get(key)?, Some(result));
    cache.invalidate(key);
    let mut wrong = Client::new(r.clone(), |_| {
        Ok(Response {
            status: 200,
            body: items[3].to_json(),
        })
    });
    assert!(wrong.get(key).is_err());
    let mut network = Client::new(r, |_| {
        Ok(Response {
            status: 503,
            body: "private".to_owned(),
        })
    });
    assert!(matches!(network.get(key), Err(Error::Http(503))));
    Ok(())
}

#[cfg(feature = "sqlite")]
#[test]
fn sqlite() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let conn = rusqlite::Connection::open_in_memory()?;
    let mut store = SqliteStore(&conn);
    store.initialize()?;
    crud(&mut store)?;
    lists(&mut store)?;
    conn.execute("UPDATE fjell_items SET owner='' WHERE kt='entry'", [])?;
    assert!(store.get(rows()[2].key()).is_err());
    Ok(())
}

#[cfg(feature = "postgres")]
#[test]
#[ignore = "requires an isolated, local PostgreSQL FJELL_TEST_DSN"]
fn postgres_temp() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let dsn = std::env::var("FJELL_TEST_DSN").expect("set FJELL_TEST_DSN");
    let mut client = postgres::Client::connect(&dsn, postgres::NoTls)?;
    let mut tx = client.transaction()?;
    tx.batch_execute(
        "CREATE TEMP TABLE fjell_session_marker (id int); SET LOCAL search_path = pg_temp;",
    )?;
    let mut store = PostgresStore(&mut tx);
    store.initialize()?;
    crud(&mut store)?;
    lists(&mut store)?;
    tx.rollback()?;
    Ok(())
}

#[cfg(feature = "sqlite")]
#[test]
fn preserve_noncanonical_json_on_conditional_write()
-> std::result::Result<(), Box<dyn std::error::Error>> {
    let conn = rusqlite::Connection::open_in_memory()?;
    let mut store = SqliteStore(&conn);
    let row = &rows()[2];
    store.initialize()?;
    store.create(row)?;
    conn.execute(
        "UPDATE fjell_items SET body=?",
        [serde_json::to_string_pretty(row.data()).unwrap()],
    )?;
    let edit = row.with_field("amountMinor", json!(107))?;
    store.replace(row, &edit)?;
    assert_eq!(store.get(row.key())?, Some(edit));
    Ok(())
}

#[test]
fn numeric_snapshot_equality_is_recursive_and_type_safe() -> Result<()> {
    let entry = &rows()[2];
    let a = entry.with_field("extra", json!([{"value": 1, "zero": -0.0}]))?;
    let b = entry.with_field("extra", json!([{"zero": 0, "value": 1.0}]))?;
    assert_eq!(a, b);
    assert!(b.data()["extra"][0]["value"].is_f64());
    for changed in [
        json!(true),
        json!("1"),
        json!(1.0000000000000002),
        Value::Null,
    ] {
        assert_ne!(
            a,
            entry.with_field("extra", json!([{"zero": 0, "value": changed}]))?
        );
    }
    assert_ne!(a, entry.with_field("extra", json!([{"value": 1}]))?);
    assert_ne!(
        entry.with_field("extra", json!([1, 2]))?,
        entry.with_field("extra", json!([2, 1]))?
    );
    Ok(())
}

#[cfg(feature = "sqlite")]
#[test]
fn sql_numeric_reencoding_preserves_guards() -> std::result::Result<(), Box<dyn std::error::Error>>
{
    let entry = &rows()[2];
    let mut source = MemoryStore::from_items(std::slice::from_ref(entry))?;
    for spelling in ["-1250.0", "-1.25e3", "-125000e-2"] {
        let db = rusqlite::Connection::open_in_memory()?;
        let mut store = SqliteStore(&db);
        store.initialize()?;
        store.create(entry)?;
        let body = entry.to_json().replace("-1250", spelling);
        db.execute("UPDATE fjell_items SET body=?", [&body])?;
        assert_eq!(store.get(entry.key())?.as_ref(), Some(entry));
        assert!(!copy_verified(&mut source, &mut store, entry.key())?);
        for value in [json!(-1250.5), json!(-1249), json!("-1250"), json!(true)] {
            let different = entry.with_field("amountMinor", value)?;
            assert!(matches!(
                store.replace(&different, entry),
                Err(Error::Conflict)
            ));
            assert!(matches!(store.remove(&different), Err(Error::Conflict)));
        }
        let actual: String = db.query_row("SELECT body FROM fjell_items", [], |row| row.get(0))?;
        assert_eq!(actual, body);
        let edited = entry.with_field("category", json!("stationery"))?;
        store.replace(entry, &edited)?;
        assert_eq!(store.get(entry.key())?.as_ref(), Some(&edited));
        db.execute("UPDATE fjell_items SET body=?", [&body])?;
        store.remove(entry)?;
        assert_eq!(store.get(entry.key())?, None);
    }
    Ok(())
}
