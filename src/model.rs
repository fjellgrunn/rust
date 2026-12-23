use crate::{Error, Result, check};
use chrono::{Datelike, NaiveDateTime};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};

const MAX_INT: u64 = (1 << 53) - 1;

pub(crate) fn kind(s: &str) -> Result<()> {
    check(
        s.starts_with(|c: char| c.is_ascii_alphabetic())
            && s.len() <= 64
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
            && !matches!(
                s,
                "constructor"
                    | "prototype"
                    | "toString"
                    | "valueOf"
                    | "hasOwnProperty"
                    | "isPrototypeOf"
                    | "propertyIsEnumerable"
                    | "toLocaleString"
            ),
        "invalid key type",
    )
}

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq, Hash)]
#[serde(untagged)]
pub enum Id {
    Text(String),
    Number(i64),
}
impl From<i64> for Id {
    fn from(v: i64) -> Self {
        Self::Number(v)
    }
}
impl From<&str> for Id {
    fn from(v: &str) -> Self {
        Self::Text(v.to_owned())
    }
}
impl From<String> for Id {
    fn from(v: String) -> Self {
        Self::Text(v)
    }
}
impl Id {
    fn validate(&self) -> Result<()> {
        check(
            match self {
                Id::Text(s) => !s.is_empty() && s.chars().count() <= 256,
                Id::Number(n) => n.unsigned_abs() <= MAX_INT,
            },
            "expected a nonempty string or safe integer identifier",
        )
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct Location {
    pub kt: String,
    pub lk: Id,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq, Hash)]
pub struct Key {
    kt: String,
    pk: Id,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    loc: Vec<Location>,
}

impl Key {
    pub fn new(kt: &str, pk: impl Into<Id>) -> Result<Self> {
        let pk = pk.into();
        kind(kt)?;
        pk.validate()?;
        Ok(Self {
            kt: kt.into(),
            pk,
            loc: vec![],
        })
    }

    pub fn child(&self, kt: &str, pk: impl Into<Id>) -> Result<Self> {
        check(self.loc.len() < 5, "at most five parent locations")?;
        let mut key = Self::new(kt, pk)?;
        key.loc.push(Location {
            kt: self.kt.clone(),
            lk: self.pk.clone(),
        });
        key.loc.extend(self.loc.iter().cloned());
        Ok(key)
    }

    pub fn parent(&self) -> Option<Self> {
        let (first, rest) = self.loc.split_first()?;
        Some(Self {
            kt: first.kt.clone(),
            pk: first.lk.clone(),
            loc: rest.to_vec(),
        })
    }
    pub fn kt(&self) -> &str {
        &self.kt
    }
    pub fn pk(&self) -> &Id {
        &self.pk
    }
    pub fn loc(&self) -> &[Location] {
        &self.loc
    }

    pub fn from_value(value: &Value) -> Result<Self> {
        let obj = value.as_object().ok_or(Error::Invalid("expected key"))?;
        let kt = value["kt"]
            .as_str()
            .ok_or(Error::Invalid("missing key type"))?;
        let pk: Id = serde_json::from_value(value["pk"].clone())
            .map_err(|_| Error::Invalid("invalid primary id"))?;
        let mut result = Self::new(kt, pk)?;
        if let Some(loc) = obj.get("loc") {
            check(
                obj.len() == 3 && loc.as_array().is_some_and(|l| (1..=5).contains(&l.len())),
                "invalid locations",
            )?;
            result.loc = serde_json::from_value(loc.clone())
                .map_err(|_| Error::Invalid("invalid location"))?;
            for part in &result.loc {
                kind(&part.kt)?;
                part.lk.validate()?;
            }
        } else {
            check(obj.len() == 2, "invalid primary key properties")?;
        }
        Ok(result)
    }

    /// Shared with the Python and TypeScript previews. Never use this as a URL.
    pub fn token(&self) -> String {
        let mut parts = vec![json!(self.kt), json!(self.pk)];
        parts.extend(self.loc.iter().map(|p| json!([p.kt, p.lk])));
        Value::Array(parts).to_string()
    }
}

fn portable(v: &Value, depth: u8) -> Result<()> {
    check(depth <= 64, "too deeply nested")?;
    match v {
        Value::Number(n) => check(
            n.as_f64().is_some_and(|f| f.abs() <= MAX_INT as f64),
            "nonportable number",
        )?,
        Value::Array(a) => {
            for el in a {
                portable(el, depth + 1)?;
            }
        }
        Value::Object(o) => {
            for el in o.values() {
                portable(el, depth + 1)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn timestamp(s: &str) -> bool {
    let format = "%Y-%m-%dT%H:%M:%S%.3fZ";
    s.len() == 24
        && s.get(17..19) != Some("60")
        && NaiveDateTime::parse_from_str(s, format)
            .is_ok_and(|t| t.year() > 0 && t.format(format).to_string() == s)
}

/// An immutable, validated JSON snapshot. Additional domain fields are preserved.
#[derive(Clone)]
pub struct Item {
    key: Key,
    data: Value,
}
// Validated numbers are finite and all accepted integers are exact in f64.
// Keep JSON booleans distinct from numbers and array order significant.
fn equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| equal(x, y))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(k, x)| b.get(k).is_some_and(|y| equal(x, y)))
        }
        _ => left == right,
    }
}
impl PartialEq for Item {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key && equal(&self.data, &other.data)
    }
}
impl Eq for Item {}
impl std::fmt::Debug for Item {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Item")
            .field("type", &self.key.kt)
            .finish_non_exhaustive()
    }
}
impl Item {
    pub fn new(data: Value) -> Result<Self> {
        portable(&data, 0)?;
        let key = Key::from_value(&data["key"])?;
        let events = data["events"]
            .as_object()
            .ok_or(Error::Invalid("missing events"))?;
        for field in ["created", "updated", "deleted"] {
            check(events.contains_key(field), "missing managed event")?;
        }
        for (field, event) in events {
            let at = event.get("at").ok_or(Error::Invalid("missing timestamp"))?;
            check(
                (at.is_null() && !matches!(field.as_str(), "created" | "updated"))
                    || at.as_str().is_some_and(timestamp),
                "expected UTC timestamp with milliseconds",
            )?;
            if let Some(by) = event.get("by") {
                Key::from_value(by)?;
            }
        }
        if let Some(refs) = data.get("refs") {
            for link in refs
                .as_object()
                .ok_or(Error::Invalid("invalid references"))?
                .values()
            {
                Key::from_value(&link["key"])?;
            }
        }
        if let Some(aggs) = data.get("aggs") {
            for group in aggs
                .as_object()
                .ok_or(Error::Invalid("invalid aggregations"))?
                .values()
            {
                for link in group
                    .as_array()
                    .ok_or(Error::Invalid("expected aggregation array"))?
                {
                    Key::from_value(&link["key"])?;
                }
            }
        }
        Ok(Self { key, data })
    }
    pub fn key(&self) -> &Key {
        &self.key
    }
    pub fn data(&self) -> &Value {
        &self.data
    }
    pub fn from_json(text: &str) -> Result<Self> {
        Self::new(parse(text)?)
    }
    pub fn to_json(&self) -> String {
        self.data.to_string()
    }
    pub fn reference(&self, name: &str) -> Result<Option<Key>> {
        self.data["refs"]
            .get(name)
            .map(|link| Key::from_value(&link["key"]))
            .transpose()
    }
    /// Replace one field, leaving the identity fixed. Callers manage event timestamps.
    pub fn with_field(&self, name: &str, value: Value) -> Result<Self> {
        check(name != "key", "cannot change identity")?;
        let mut copy = self.data.clone();
        copy[name] = value;
        Self::new(copy)
    }
}

// Parsing straight into a Value silently accepts duplicate keys, including two owners.
// Walk maps once, rejecting duplicate names before any identity is interpreted.
struct Unique(Value);
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> std::result::Result<Self, D::Error> {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = Unique;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("JSON")
            }
            fn visit_bool<E>(self, x: bool) -> std::result::Result<Unique, E> {
                Ok(Unique(json!(x)))
            }
            fn visit_str<E>(self, x: &str) -> std::result::Result<Unique, E> {
                Ok(Unique(json!(x)))
            }
            fn visit_f64<E>(self, x: f64) -> std::result::Result<Unique, E> {
                Ok(Unique(json!(x)))
            }
            fn visit_u64<E>(self, x: u64) -> std::result::Result<Unique, E> {
                Ok(Unique(json!(x)))
            }
            fn visit_i64<E>(self, x: i64) -> std::result::Result<Unique, E> {
                Ok(Unique(json!(x)))
            }
            fn visit_unit<E>(self) -> std::result::Result<Unique, E> {
                Ok(Unique(Value::Null))
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> std::result::Result<Unique, A::Error> {
                let mut arr = vec![];
                while let Some(Unique(el)) = seq.next_element()? {
                    arr.push(el);
                }
                Ok(Unique(Value::Array(arr)))
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> std::result::Result<Unique, A::Error> {
                let mut obj = BTreeMap::<String, Value>::new();
                while let Some((key, Unique(el))) = map.next_entry()? {
                    if obj.insert(key, el).is_some() {
                        return Err(serde::de::Error::custom("duplicate property"));
                    }
                }
                Ok(Unique(Value::Object(obj.into_iter().collect())))
            }
        }
        de.deserialize_any(Visitor)
    }
}

fn parse(text: &str) -> Result<Value> {
    serde_json::from_str::<Unique>(text)
        .map(|x| x.0)
        .map_err(|_| Error::Invalid("invalid or ambiguous JSON"))
}

fn distinct(items: &[Item]) -> Result<()> {
    let mut seen = HashSet::new();
    check(
        items.iter().all(|row| seen.insert(row.key())),
        "duplicate key in snapshot",
    )
}
pub fn loads(text: &str) -> Result<Vec<Item>> {
    let Value::Array(rows) = parse(text)? else {
        return Err(Error::Invalid("expected item array"));
    };
    let items = rows
        .into_iter()
        .map(Item::new)
        .collect::<Result<Vec<_>>>()?;
    distinct(&items)?;
    Ok(items)
}
pub fn dumps(items: &[Item]) -> Result<String> {
    distinct(items)?;
    Ok(Value::Array(items.iter().map(|x| x.data.clone()).collect()).to_string())
}
