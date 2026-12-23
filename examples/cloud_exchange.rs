//! Read the synthetic Python fixture on two loopback emulators and write back.
//! No credential discovery, redirects, external endpoints or live project IDs.
use fjell::{Error, Firestore, Gcs, IdType, Item, Key, Route, Segment, Store, loads};
use http::{Request, Response};
use serde_json::json;
use std::{env, time::Duration};

fn send(host: &str, mut request: Request<Vec<u8>>) -> fjell::Result<Response<Vec<u8>>> {
    assert!(request.uri().authority().is_none());
    *request.uri_mut() = format!("http://{host}{}", request.uri())
        .parse()
        .expect("loopback URL");
    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .proxy(None)
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .new_agent();
    let mut response = agent
        .run(request)
        .map_err(|e| Error::Backend("test request", Box::new(e)))?;
    let body = response
        .body_mut()
        .read_to_vec()
        .map_err(|e| Error::Backend("test response", Box::new(e)))?;
    Ok(Response::builder()
        .status(response.status())
        .body(body)
        .unwrap())
}
fn route(kt: &str) -> fjell::Result<Route> {
    if kt == "merchant" {
        return Route::new(vec![Segment::new("merchants", "merchant", IdType::Text)?]);
    }
    let mut segments = vec![Segment::new("accounts", "account", IdType::Text)?];
    if kt != "account" {
        segments.push(Segment::new("statements", "statement", IdType::Text)?);
    }
    if kt == "entry" {
        segments.push(Segment::new("entries", "entry", IdType::Number)?);
    }
    Route::new(segments)
}

fn exchange(store: &mut dyn Store, row: &Item, verify: bool) -> fjell::Result<()> {
    let key = row.key();
    let edited = row.with_field("category", json!("reviewed"))?;
    let other = Key::new("account", "acct-8")?
        .child("statement", "2026-11")?
        .child("entry", 0)?;
    let mut data = row.data().clone();
    data["key"] = json!(other);
    let second = Item::new(data)?;
    let target = key.kt() == "entry" && key.pk() == &0.into();
    if verify && target {
        assert_eq!(
            store.get(key)?,
            Some(row.with_field("category", json!("confirmed"))?)
        );
        assert!(store.get(&other)?.is_none());
    } else {
        assert_eq!(store.get(key)?.as_ref(), Some(row));
        if target {
            assert!(store.get(&other)?.is_none());
            assert!(matches!(store.create(row), Err(Error::Duplicate)));
            store.replace(row, &edited)?;
            assert!(matches!(store.remove(row), Err(Error::Conflict)));
            store.create(&second)?;
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let namespace = env::args().nth(1).ok_or("pass the synthetic namespace")?;
    let action = env::args().nth(2).ok_or("choose edit or verify")?;
    assert!(matches!(action.as_str(), "edit" | "verify"));
    assert!(
        namespace.len() == 35
            && namespace.starts_with("run")
            && namespace[3..].bytes().all(|b| b.is_ascii_hexdigit())
    );
    assert_eq!(env::var("FIRESTORE_EMULATOR_HOST")?, "127.0.0.1:8787");
    assert_eq!(env::var("STORAGE_EMULATOR_HOST")?, "http://127.0.0.1:8788");
    for row in loads(include_str!("../fixtures/items.json"))? {
        let r = route(row.key().kt())?;
        let mut documents = Firestore::new("demo-fjell", &namespace, r.clone(), |req| {
            send("127.0.0.1:8787", req)
        })?;
        let mut objects = Gcs::new(&format!("demo-{namespace}"), &namespace, r, |req| {
            send("127.0.0.1:8788", req)
        })?;
        exchange(&mut documents, &row, action == "verify")?;
        exchange(&mut objects, &row, action == "verify")?;
    }
    println!("Verified both loopback stores ({action}).");
    Ok(())
}
