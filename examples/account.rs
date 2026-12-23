//! Read a snapshot from another language or use the bundled example.
use fjell::{
    Cache, Client, Endpoint, IdType, Key, MemoryStore, Reader, Result, Route, Segment, dumps, loads,
};
use std::time::Duration;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let file = args.next();
    let data = match file.as_deref() {
        None | Some("--items") => include_str!("../fixtures/items.json").to_owned(),
        Some(path) => std::fs::read_to_string(path)?,
    };
    let items = loads(&data)?;
    if file.as_deref() == Some("--items") || args.next().as_deref() == Some("--items") {
        println!("{}", dumps(&items)?);
        return Ok(());
    }
    let statement = Key::new("account", "acct-7")?.child("statement", "2026-11")?;
    let key = statement.child("entry", 0)?;
    let route = Route::new(vec![
        Segment::new("accounts", "account", IdType::Text)?,
        Segment::new("statements", "statement", IdType::Text)?,
        Segment::new("entries", "entry", IdType::Number)?,
    ])?;
    let db = MemoryStore::from_items(&items)?;
    let mut server = Endpoint::new(
        route.clone(),
        db,
        |k| k.parent().as_ref() == Some(&statement),
        &["amountMinor", "currency"],
        &[],
    )?;
    println!("{}", route.path(&key)?);
    let client = Client::new(route, |path| server.get(path));
    let mut cache = Cache::new(client, Duration::from_secs(30), 128)?;
    let entry = cache.get(&key)?.ok_or(fjell::Error::Conflict)?;
    assert_eq!(cache.get(&key)?.as_ref(), Some(&entry));
    println!("{}", entry.to_json());
    Ok(())
}
