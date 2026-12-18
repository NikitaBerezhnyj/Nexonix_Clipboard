use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Content {
    Text { text: String },
    Image { png: Vec<u8> },
    Files { paths: Vec<String> },
    Html { html: String, text: String },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Clip {
    pub id: i64,
    pub content: Content,
    pub pinned: bool,
    pub updated_at: i64,
}

pub struct Store {
    conn: Connection,
}

impl Content {
    fn kind(&self) -> &'static str {
        match self {
            Content::Text { .. } => "text",
            Content::Image { .. } => "image",
            Content::Files { .. } => "files",
            Content::Html { .. } => "html",
        }
    }

    fn hash(&self) -> String {
        let mut h = Sha256::new();
        h.update(self.kind().as_bytes());
        match self {
            Content::Text { text } => h.update(text.as_bytes()),
            Content::Image { png } => h.update(png),
            Content::Files { paths } => h.update(paths.join("\n").as_bytes()),
            Content::Html { html, .. } => h.update(html.as_bytes()),
        }
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }

    fn search_text(&self) -> Option<String> {
        match self {
            Content::Text { text } | Content::Html { text, .. } => Some(text.clone()),
            Content::Files { paths } => Some(paths.join("\n")),
            Content::Image { .. } => None,
        }
    }

    fn is_empty(&self) -> bool {
        match self {
            Content::Text { text } => text.is_empty(),
            Content::Image { png } => png.is_empty(),
            Content::Files { paths } => paths.is_empty(),
            Content::Html { html, text } => html.is_empty() && text.is_empty(),
        }
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn clip_from_row(row: &Row) -> rusqlite::Result<Clip> {
    let kind: String = row.get("kind")?;
    let text: Option<String> = row.get("search_text")?;
    let data: Option<Vec<u8>> = row.get("data")?;
    let html: Option<String> = row.get("html")?;
    let content = match kind.as_str() {
        "image" => Content::Image { png: data.unwrap_or_default() },
        "files" => Content::Files {
            paths: serde_json::from_slice(&data.unwrap_or_default()).unwrap_or_default(),
        },
        "html" => Content::Html { html: html.unwrap_or_default(), text: text.unwrap_or_default() },
        _ => Content::Text { text: text.unwrap_or_default() },
    };
    Ok(Clip {
        id: row.get("id")?,
        content,
        pinned: row.get("pinned")?,
        updated_at: row.get("updated_at")?,
    })
}

const COLUMNS: &str = "id, kind, search_text, data, html, pinned, updated_at";
const ORDER: &str = "ORDER BY pinned DESC, seq DESC";

impl Store {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        Self::init(Connection::open(path)?)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> rusqlite::Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> rusqlite::Result<Self> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS clips (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                seq INTEGER NOT NULL,
                kind TEXT NOT NULL,
                hash TEXT NOT NULL UNIQUE,
                search_text TEXT,
                data BLOB,
                html TEXT,
                pinned INTEGER NOT NULL DEFAULT 0,
                updated_at INTEGER NOT NULL
            );",
        )?;
        Ok(Self { conn })
    }

    fn next_seq(&self) -> rusqlite::Result<i64> {
        self.conn
            .query_row("SELECT COALESCE(MAX(seq), 0) + 1 FROM clips", [], |r| r.get(0))
    }

    /// Returns the clip id; an existing identical clip is moved to the top. Empty content is ignored.
    pub fn insert(&self, content: &Content) -> rusqlite::Result<Option<i64>> {
        if content.is_empty() {
            return Ok(None);
        }
        let hash = content.hash();
        let seq = self.next_seq()?;
        let now = now_ms();
        let existing: Option<i64> = self
            .conn
            .query_row("SELECT id FROM clips WHERE hash = ?1", [&hash], |r| r.get(0))
            .optional()?;
        if let Some(id) = existing {
            self.conn.execute(
                "UPDATE clips SET seq = ?1, updated_at = ?2 WHERE id = ?3",
                params![seq, now, id],
            )?;
            return Ok(Some(id));
        }
        let (data, html): (Option<Vec<u8>>, Option<&str>) = match content {
            Content::Image { png } => (Some(png.clone()), None),
            Content::Files { paths } => (Some(serde_json::to_vec(paths).unwrap_or_default()), None),
            Content::Html { html, .. } => (None, Some(html)),
            Content::Text { .. } => (None, None),
        };
        self.conn.execute(
            "INSERT INTO clips (seq, kind, hash, search_text, data, html, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![seq, content.kind(), hash, content.search_text(), data, html, now],
        )?;
        Ok(Some(self.conn.last_insert_rowid()))
    }

    pub fn touch(&self, id: i64) -> rusqlite::Result<()> {
        let seq = self.next_seq()?;
        self.conn.execute(
            "UPDATE clips SET seq = ?1, updated_at = ?2 WHERE id = ?3",
            params![seq, now_ms(), id],
        )?;
        Ok(())
    }

    pub fn get(&self, id: i64) -> rusqlite::Result<Option<Clip>> {
        self.conn
            .query_row(&format!("SELECT {COLUMNS} FROM clips WHERE id = ?1"), [id], clip_from_row)
            .optional()
    }

    pub fn list(&self) -> rusqlite::Result<Vec<Clip>> {
        let mut stmt = self.conn.prepare(&format!("SELECT {COLUMNS} FROM clips {ORDER}"))?;
        let rows = stmt.query_map([], clip_from_row)?;
        rows.collect()
    }

    /// Case-insensitive substring match on text, html text and file paths.
    pub fn search(&self, query: &str) -> rusqlite::Result<Vec<Clip>> {
        let escaped = query.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {COLUMNS} FROM clips WHERE search_text LIKE ?1 ESCAPE '\\' {ORDER}"
        ))?;
        let rows = stmt.query_map([format!("%{escaped}%")], clip_from_row)?;
        rows.collect()
    }

    pub fn set_pinned(&self, id: i64, pinned: bool) -> rusqlite::Result<()> {
        self.conn
            .execute("UPDATE clips SET pinned = ?1 WHERE id = ?2", params![pinned, id])?;
        Ok(())
    }

    pub fn delete(&self, id: i64) -> rusqlite::Result<()> {
        self.conn.execute("DELETE FROM clips WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn clear_unpinned(&self) -> rusqlite::Result<()> {
        self.conn.execute("DELETE FROM clips WHERE pinned = 0", [])?;
        Ok(())
    }

    /// Keeps the `limit` newest unpinned clips; pinned clips do not count toward the limit.
    pub fn evict(&self, limit: usize) -> rusqlite::Result<()> {
        self.conn.execute(
            "DELETE FROM clips WHERE pinned = 0 AND id NOT IN (
                SELECT id FROM clips WHERE pinned = 0 ORDER BY seq DESC LIMIT ?1
            )",
            [limit as i64],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(s: &str) -> Content {
        Content::Text { text: s.into() }
    }

    fn texts(clips: &[Clip]) -> Vec<String> {
        clips
            .iter()
            .map(|c| match &c.content {
                Content::Text { text } => text.clone(),
                _ => "?".into(),
            })
            .collect()
    }

    fn store() -> Store {
        Store::open_in_memory().unwrap()
    }

    #[test]
    fn insert_roundtrips_all_kinds() {
        let s = store();
        let all = [
            text("hello"),
            Content::Image { png: vec![1, 2, 3] },
            Content::Files { paths: vec!["/a/b".into(), "/c".into()] },
            Content::Html { html: "<b>x</b>".into(), text: "x".into() },
        ];
        for c in &all {
            let id = s.insert(c).unwrap().unwrap();
            assert_eq!(&s.get(id).unwrap().unwrap().content, c);
        }
        assert_eq!(s.list().unwrap().len(), 4);
    }

    #[test]
    fn empty_content_is_ignored() {
        let s = store();
        assert_eq!(s.insert(&text("")).unwrap(), None);
        assert_eq!(s.insert(&Content::Files { paths: vec![] }).unwrap(), None);
        assert!(s.list().unwrap().is_empty());
    }

    #[test]
    fn dedupe_moves_existing_clip_to_top() {
        let s = store();
        let a = s.insert(&text("a")).unwrap().unwrap();
        s.insert(&text("b")).unwrap();
        let again = s.insert(&text("a")).unwrap().unwrap();
        assert_eq!(a, again);
        let list = s.list().unwrap();
        assert_eq!(texts(&list), ["a", "b"]);
    }

    #[test]
    fn same_text_in_different_kinds_is_not_deduped() {
        let s = store();
        s.insert(&text("x")).unwrap();
        s.insert(&Content::Html { html: "x".into(), text: "x".into() }).unwrap();
        assert_eq!(s.list().unwrap().len(), 2);
    }

    #[test]
    fn list_orders_pinned_first_then_newest() {
        let s = store();
        let a = s.insert(&text("a")).unwrap().unwrap();
        s.insert(&text("b")).unwrap();
        s.insert(&text("c")).unwrap();
        assert_eq!(texts(&s.list().unwrap()), ["c", "b", "a"]);
        s.set_pinned(a, true).unwrap();
        assert_eq!(texts(&s.list().unwrap()), ["a", "c", "b"]);
        s.set_pinned(a, false).unwrap();
        assert_eq!(texts(&s.list().unwrap()), ["c", "b", "a"]);
    }

    #[test]
    fn pinned_clip_survives_clear_and_eviction() {
        let s = store();
        let p = s.insert(&text("pinned")).unwrap().unwrap();
        s.set_pinned(p, true).unwrap();
        s.insert(&text("x")).unwrap();
        s.insert(&text("y")).unwrap();
        s.evict(0).unwrap();
        assert_eq!(texts(&s.list().unwrap()), ["pinned"]);
        s.insert(&text("z")).unwrap();
        s.clear_unpinned().unwrap();
        assert_eq!(texts(&s.list().unwrap()), ["pinned"]);
    }

    #[test]
    fn evict_keeps_newest_unpinned_up_to_limit() {
        let s = store();
        let p = s.insert(&text("pinned")).unwrap().unwrap();
        s.set_pinned(p, true).unwrap();
        for t in ["a", "b", "c", "d"] {
            s.insert(&text(t)).unwrap();
        }
        s.evict(2).unwrap();
        assert_eq!(texts(&s.list().unwrap()), ["pinned", "d", "c"]);
    }

    #[test]
    fn delete_removes_clip_even_if_pinned() {
        let s = store();
        let a = s.insert(&text("a")).unwrap().unwrap();
        s.set_pinned(a, true).unwrap();
        s.delete(a).unwrap();
        assert!(s.get(a).unwrap().is_none());
    }

    #[test]
    fn search_matches_text_html_and_files_case_insensitively() {
        let s = store();
        s.insert(&text("Hello World")).unwrap();
        s.insert(&Content::Html { html: "<i>hello html</i>".into(), text: "hello html".into() }).unwrap();
        s.insert(&Content::Files { paths: vec!["/home/me/report.pdf".into()] }).unwrap();
        s.insert(&Content::Image { png: vec![9] }).unwrap();
        assert_eq!(s.search("hello").unwrap().len(), 2);
        assert_eq!(s.search("REPORT").unwrap().len(), 1);
        assert!(s.search("nothing").unwrap().is_empty());
    }

    #[test]
    fn search_treats_wildcards_literally() {
        let s = store();
        s.insert(&text("100% sure")).unwrap();
        s.insert(&text("1000 sure")).unwrap();
        assert_eq!(texts(&s.search("100%").unwrap()), ["100% sure"]);
        assert!(s.search("_").unwrap().is_empty());
    }

    #[test]
    fn file_store_persists_between_opens() {
        let path = std::env::temp_dir().join(format!("nexonix-store-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        Store::open(&path).unwrap().insert(&text("keep")).unwrap();
        assert_eq!(texts(&Store::open(&path).unwrap().list().unwrap()), ["keep"]);
        let _ = std::fs::remove_file(&path);
    }
}
