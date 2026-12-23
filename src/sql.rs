//! The caller owns the connection and decides when to commit or roll back.
use crate::Collection;
use crate::{
    Error, Item, Key, Reader, Result, Store, check,
    store::{page, same},
};

fn owner(key: Option<&Key>) -> String {
    key.map(Key::token).unwrap_or_default()
}

fn decode((token, kt, scope, body): (String, String, String, String)) -> Result<Item> {
    let item = Item::from_json(&body)?;
    let key = item.key();
    check(
        key.token() == token && key.kt() == kt && owner(key.parent().as_ref()) == scope,
        "inconsistent stored identity",
    )?;
    Ok(item)
}
// Compare logical JSON, then condition the mutation on the exact stored
// representation. Another language may serialize numbers or spacing differently.
fn original(raw: Option<String>, expected: &Item) -> Result<String> {
    let data = raw.ok_or(Error::Conflict)?;
    if &Item::from_json(&data)? != expected {
        return Err(Error::Conflict);
    }
    Ok(data)
}

fn matched(n: u64, failure: Error) -> Result<()> {
    if n == 1 { Ok(()) } else { Err(failure) }
}

#[cfg(feature = "sqlite")]
pub struct SqliteStore<'a>(pub &'a rusqlite::Connection);
#[cfg(feature = "sqlite")]
impl SqliteStore<'_> {
    fn body(&mut self, expected: &Item) -> Result<String> {
        let k = expected.key();
        use rusqlite::OptionalExtension;
        let body = original(
            self.0
                .query_row(
                    "SELECT body FROM fjell_items WHERE token=?",
                    [k.token()],
                    |r| r.get(0),
                )
                .optional()?,
            expected,
        )?;
        Ok(body)
    }

    pub fn initialize(&self) -> Result<()> {
        self.0.execute_batch(
            "CREATE TABLE IF NOT EXISTS fjell_items(
            token TEXT COLLATE BINARY PRIMARY KEY NOT NULL, kt TEXT COLLATE BINARY NOT NULL,
            owner TEXT COLLATE BINARY NOT NULL, body TEXT COLLATE BINARY NOT NULL);
            CREATE INDEX IF NOT EXISTS fjell_parent ON fjell_items(kt,owner,token);",
        )?;
        Ok(())
    }
}
#[cfg(feature = "sqlite")]
impl Reader for SqliteStore<'_> {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        use rusqlite::OptionalExtension;
        self.0
            .query_row(
                "SELECT token, kt, owner, body FROM fjell_items WHERE token=?",
                [key.token()],
                |r| r.try_into(),
            )
            .optional()?
            .map(decode)
            .transpose()
    }
}
#[cfg(feature = "sqlite")]
impl Collection for SqliteStore<'_> {
    fn children(
        &mut self,
        kt: &str,
        parent: Option<&Key>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Item>> {
        page(kt, limit, offset)?;
        let mut st = self.0.prepare(
            "SELECT token,kt,owner,body FROM fjell_items
                            WHERE kt=? AND owner=? ORDER BY token LIMIT ? OFFSET ?",
        )?;
        let rows = st.query_map((kt, owner(parent), limit as i64, offset as i64), |r| {
            r.try_into()
        })?;
        rows.map(|r| decode(r?)).collect()
    }
}
#[cfg(feature = "sqlite")]
impl Store for SqliteStore<'_> {
    fn create(&mut self, item: &Item) -> Result<()> {
        let k = item.key();
        let n = self.0.execute(
            "INSERT INTO fjell_items (token,kt,owner,body)
             VALUES (?,?,?,?) ON CONFLICT(token) DO NOTHING",
            (
                k.token(),
                k.kt(),
                owner(k.parent().as_ref()),
                item.to_json(),
            ),
        )?;
        matched(n as u64, Error::Duplicate)
    }
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()> {
        same(expected, replacement)?;
        let k = expected.key();
        let body = self.body(expected)?;
        let n = self.0.execute(
            "UPDATE fjell_items SET body=? WHERE token=? AND kt=? AND owner=? AND body=?",
            (
                replacement.to_json(),
                k.token(),
                k.kt(),
                owner(k.parent().as_ref()),
                body,
            ),
        )?;
        matched(n as u64, Error::Conflict)
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        let k = expected.key();
        let body = self.body(expected)?;
        let n = self.0.execute(
            "DELETE FROM fjell_items WHERE token=? AND kt=? AND owner=? AND body=?",
            (k.token(), k.kt(), owner(k.parent().as_ref()), body),
        )?;
        matched(n as u64, Error::Conflict)
    }
}

#[cfg(feature = "postgres")]
pub struct PostgresStore<'a, C: postgres::GenericClient>(pub &'a mut C);
#[cfg(feature = "postgres")]
impl<C: postgres::GenericClient> PostgresStore<'_, C> {
    fn body(&mut self, expected: &Item) -> Result<String> {
        let k = expected.key();
        let body = original(
            self.0
                .query_opt("SELECT body FROM fjell_items WHERE token=$1", &[&k.token()])?
                .map(|r| r.try_get(0))
                .transpose()?,
            expected,
        )?;
        Ok(body)
    }

    pub fn initialize(&mut self) -> Result<()> {
        self.0.batch_execute(
            r#"CREATE TABLE IF NOT EXISTS fjell_items(
            token TEXT COLLATE "C" PRIMARY KEY NOT NULL, kt TEXT COLLATE "C" NOT NULL,
            owner TEXT COLLATE "C" NOT NULL, body TEXT COLLATE "C" NOT NULL);
            CREATE INDEX IF NOT EXISTS fjell_parent ON fjell_items(kt,owner,token);"#,
        )?;
        Ok(())
    }
}
#[cfg(feature = "postgres")]
fn from_pg(row: postgres::Row) -> Result<Item> {
    decode((
        row.try_get(0)?,
        row.try_get(1)?,
        row.try_get(2)?,
        row.try_get(3)?,
    ))
}
#[cfg(feature = "postgres")]
impl<C: postgres::GenericClient> Reader for PostgresStore<'_, C> {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        self.0
            .query_opt(
                "SELECT token,kt,owner,body FROM fjell_items WHERE token=$1",
                &[&key.token()],
            )?
            .map(from_pg)
            .transpose()
    }
}
#[cfg(feature = "postgres")]
impl<C: postgres::GenericClient> Collection for PostgresStore<'_, C> {
    fn children(
        &mut self,
        kt: &str,
        parent: Option<&Key>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Item>> {
        page(kt, limit, offset)?;
        let rows = self.0.query(
            "SELECT token,kt,owner,body FROM fjell_items
                         WHERE kt=$1 AND owner=$2 ORDER BY token LIMIT $3 OFFSET $4",
            &[&kt, &owner(parent), &(limit as i64), &(offset as i64)],
        )?;
        rows.into_iter().map(from_pg).collect()
    }
}
#[cfg(feature = "postgres")]
impl<C: postgres::GenericClient> Store for PostgresStore<'_, C> {
    fn create(&mut self, item: &Item) -> Result<()> {
        let k = item.key();
        let n = self.0.execute(
            "INSERT INTO fjell_items (token,kt,owner,body)
            VALUES ($1,$2,$3,$4) ON CONFLICT(token) DO NOTHING",
            &[
                &k.token(),
                &k.kt(),
                &owner(k.parent().as_ref()),
                &item.to_json(),
            ],
        )?;
        matched(n, Error::Duplicate)
    }
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()> {
        same(expected, replacement)?;
        let k = expected.key();
        let body = self.body(expected)?;
        let n = self.0.execute(
            "UPDATE fjell_items SET body=$1 WHERE token=$2 AND kt=$3 AND owner=$4 AND body=$5",
            &[
                &replacement.to_json(),
                &k.token(),
                &k.kt(),
                &owner(k.parent().as_ref()),
                &body,
            ],
        )?;
        matched(n, Error::Conflict)
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        let k = expected.key();
        let body = self.body(expected)?;
        let n = self.0.execute(
            "DELETE FROM fjell_items WHERE token=$1 AND kt=$2 AND owner=$3 AND body=$4",
            &[&k.token(), &k.kt(), &owner(k.parent().as_ref()), &body],
        )?;
        matched(n, Error::Conflict)
    }
}
