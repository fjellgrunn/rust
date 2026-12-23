use fjell::{Graph, Item, Library, MemoryStore, Reader, Result, Store, loads, validation};
use serde_json::Value;

#[test]
fn domain_and_graph_share_types() -> Result<()> {
    let rows = loads(include_str!("../fixtures/items.json"))?;
    validation::validate_snapshot(&rows)?;
    let policy = |before: Option<&Item>, after: Option<&Item>| before.is_some() && after.is_some();
    let mut domain = Library::new(MemoryStore::from_items(&rows)?, policy);
    let key: &fjell_types::Key = rows[2].key();
    assert_eq!(domain.get(key)?.as_ref(), Some(&rows[2]));
    assert!(domain.remove(&rows[2]).is_err());
    let schema = serde_json::from_str(include_str!("../fixtures/schema.json")).unwrap();
    let request = serde_json::from_str(include_str!("../fixtures/query.json")).unwrap();
    let expected: Value = serde_json::from_str(include_str!("../fixtures/result.json")).unwrap();
    let graph: fjell_graph_api::Graph = Graph::new(&schema, rows)?;
    assert_eq!(graph.query(&request, |_| true)?, expected);
    assert!(graph.query(&request, |_| false)?.is_null());
    Ok(())
}
