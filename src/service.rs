//! Read-side components. Use a separate endpoint, client and cache for each
//! authorization scope. The host supplies authentication, routing and transport.
use crate::{Error, Id, Item, Key, Reader, Result, check, model::kind};
use serde_json::json;
use std::{
    collections::{HashMap, VecDeque},
    time::{Duration, Instant},
};

pub struct Cache<R> {
    reader: R,
    capacity: usize,
    ttl: Duration,
    entries: VecDeque<(Instant, Item)>,
}
impl<R: Reader> Cache<R> {
    pub fn new(reader: R, ttl: Duration, capacity: usize) -> Result<Self> {
        check(!ttl.is_zero() && capacity > 0, "invalid cache bounds")?;
        Ok(Self {
            reader,
            capacity,
            ttl,
            entries: VecDeque::new(),
        })
    }
    pub fn invalidate(&mut self, key: &Key) {
        self.entries.retain(|(_, item)| item.key() != key);
    }
    pub fn clear(&mut self) {
        self.entries.clear();
    }
    pub fn into_inner(self) -> R {
        self.reader
    }
}
impl<R: Reader> Reader for Cache<R> {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        if let Some((i, _)) = self
            .entries
            .iter()
            .enumerate()
            .find(|(_, (_, item))| item.key() == key)
            && let Some((at, item)) = self.entries.remove(i)
            && at.elapsed() < self.ttl
        {
            self.entries.push_back((at, item.clone()));
            return Ok(Some(item));
        }
        let item = self.reader.get(key)?;
        if let Some(row) = &item {
            check(row.key() == key, "unexpected identity")?;
            if self.entries.len() == self.capacity {
                self.entries.pop_front();
            }
            self.entries.push_back((Instant::now(), row.clone()));
        }
        Ok(item)
    }
}

#[derive(Default)]
pub struct Registry<'a>(HashMap<Vec<String>, Box<dyn Reader + 'a>>);
impl<'a> Registry<'a> {
    pub fn register(&mut self, coordinate: &[&str], reader: impl Reader + 'a) -> Result<()> {
        check((1..=6).contains(&coordinate.len()), "invalid coordinate")?;
        for kt in coordinate {
            kind(kt)?;
        }
        let types: Vec<_> = coordinate.iter().map(|s| s.to_string()).collect();
        check(!self.0.contains_key(&types), "already registered")?;
        self.0.insert(types, Box::new(reader));
        Ok(())
    }
}
impl Reader for Registry<'_> {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        let mut types = vec![key.kt().to_owned()];
        types.extend(key.loc().iter().map(|l| l.kt.clone()));
        let reader = self
            .0
            .get_mut(&types)
            .ok_or(Error::Invalid("unknown coordinate"))?;
        let item = reader.get(key)?;
        check(
            item.as_ref().is_none_or(|row| row.key() == key),
            "registry identity mismatch",
        )?;
        Ok(item)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdType {
    Text,
    Number,
}
#[derive(Clone, Debug)]
pub struct Segment {
    collection: String,
    kt: String,
    id_type: IdType,
}
impl Segment {
    pub fn new(collection: &str, kt: &str, id_type: IdType) -> Result<Self> {
        kind(collection)?;
        kind(kt)?;
        Ok(Self {
            collection: collection.to_string(),
            kt: kt.to_string(),
            id_type,
        })
    }
    fn parse(&self, value: &str) -> Result<Id> {
        check(
            !value.is_empty()
                && value.len() <= 256
                && value
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
            "unsupported path segment",
        )?;
        match self.id_type {
            IdType::Text => Ok(value.into()),
            IdType::Number => {
                let n = value
                    .parse::<i64>()
                    .map_err(|_| Error::Invalid("invalid integer"))?;
                check(n.to_string() == value, "noncanonical integer")?;
                Ok(n.into())
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Route(Vec<Segment>);
impl Route {
    pub fn new(segments: Vec<Segment>) -> Result<Self> {
        check((1..=6).contains(&segments.len()), "invalid depth")?;
        Ok(Self(segments))
    }
    pub fn path(&self, key: &Key) -> Result<String> {
        check(key.loc().len() + 1 == self.0.len(), "wrong route depth")?;
        let pairs = key
            .loc()
            .iter()
            .rev()
            .map(|loc| (loc.kt.as_str(), &loc.lk))
            .chain(std::iter::once((key.kt(), key.pk())));
        let mut path = String::new();
        for (seg, (kt, id)) in self.0.iter().zip(pairs) {
            let value = match id {
                Id::Text(s) => s.clone(),
                Id::Number(n) => n.to_string(),
            };
            check(seg.kt == kt && seg.parse(&value)? == *id, "route mismatch")?;
            path.push_str(&format!("/{}/{}", seg.collection, value));
        }
        Ok(path)
    }
    pub fn parse(&self, path: &str) -> Result<Key> {
        let parts: Vec<_> = path.split('/').take(14).collect();
        check(
            parts[0].is_empty() && parts.len() == self.0.len() * 2 + 1,
            "wrong path",
        )?;
        let mut key: Option<Key> = None;
        for (i, seg) in self.0.iter().enumerate() {
            check(parts[2 * i + 1] == seg.collection, "wrong collection")?;
            let id = seg.parse(parts[2 * i + 2])?;
            key = Some(match key {
                None => Key::new(&seg.kt, id)?,
                Some(k) => k.child(&seg.kt, id)?,
            });
        }
        key.ok_or(Error::Invalid("empty route"))
    }
}

#[derive(Clone, Debug)]
pub struct Response {
    pub status: u16,
    pub body: String,
}
impl Response {
    pub const HEADERS: [(&'static str, &'static str); 2] = [
        ("Content-Type", "application/json"),
        ("Cache-Control", "private, no-store"),
    ];
    fn empty(status: u16) -> Self {
        Self {
            status,
            body: String::new(),
        }
    }
}

/// Allowlist scalar properties and reference keys. Managed event actors and
/// populated relationship data never pass through automatically.
pub struct Endpoint<R, F> {
    route: Route,
    reader: R,
    can_read: F,
    fields: Vec<String>,
    refs: Vec<String>,
}
impl<R: Reader, F: Fn(&Key) -> bool> Endpoint<R, F> {
    pub fn new(
        route: Route,
        reader: R,
        can_read: F,
        fields: &[&str],
        refs: &[&str],
    ) -> Result<Self> {
        for s in fields.iter().chain(refs) {
            kind(s)?;
        }
        check(
            fields
                .iter()
                .all(|s| !matches!(*s, "key" | "events" | "refs" | "aggs")),
            "reserved field",
        )?;
        Ok(Self {
            route,
            reader,
            can_read,
            fields: fields.iter().map(|s| s.to_string()).collect(),
            refs: refs.iter().map(|s| s.to_string()).collect(),
        })
    }
    pub fn get(&mut self, path: &str) -> Result<Response> {
        let Ok(key) = self.route.parse(path) else {
            return Ok(Response::empty(400));
        };
        log::debug!("read {}", key.kt());
        if !(self.can_read)(&key) {
            return Ok(Response::empty(404));
        }
        let Some(item) = self.reader.get(&key)? else {
            return Ok(Response::empty(404));
        };
        check(item.key() == &key, "unexpected identity")?;
        let data = item.data();
        if !data["events"]["deleted"]["at"].is_null() {
            return Ok(Response::empty(404));
        }
        let mut out = json!({"key":key,"events":{}});
        for event in ["created", "updated", "deleted"] {
            out["events"][event] = json!({"at":data["events"][event]["at"]});
        }
        for field in &self.fields {
            let v = data.get(field).ok_or(Error::Invalid("missing field"))?;
            check(!v.is_object() && !v.is_array(), "expected a public scalar")?;
            out[field] = v.clone();
        }
        for name in &self.refs {
            if let Some(target) = item.reference(name)?
                && (self.can_read)(&target)
            {
                out["refs"][name] = json!({"key":target});
            }
        }
        Ok(Response {
            status: 200,
            body: Item::new(out)?.to_json(),
        })
    }
}

/// Supply an application transport which performs a GET and enforces timeouts.
pub struct Client<F> {
    route: Route,
    send: F,
}
impl<F: FnMut(&str) -> Result<Response>> Client<F> {
    pub fn new(route: Route, send: F) -> Self {
        Self { route, send }
    }
}
impl<F: FnMut(&str) -> Result<Response>> Reader for Client<F> {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        let response = (self.send)(&self.route.path(key)?)?;
        match response.status {
            404 => Ok(None),
            200 => {
                let item = Item::from_json(&response.body)?;
                check(item.key() == key, "response identity mismatch")?;
                Ok(Some(item))
            }
            status => Err(Error::Http(status)),
        }
    }
}

/// A writable backing store enables mutation forwarding. Invalidate even after
/// an error because the outcome of a failed network operation can be unknown.
impl<S: crate::Store> crate::Store for Cache<S> {
    fn create(&mut self, item: &Item) -> Result<()> {
        self.invalidate(item.key());
        self.reader.create(item)
    }
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()> {
        self.invalidate(expected.key());
        self.reader.replace(expected, replacement)
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        self.invalidate(expected.key());
        self.reader.remove(expected)
    }
}
