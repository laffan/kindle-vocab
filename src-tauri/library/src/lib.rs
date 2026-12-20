pub mod definitions;
use rusqlite::{params, Connection, OpenFlags};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(serde::Serialize)]
pub struct Word {
    pub word: String,
    pub lang: String,
    pub time: i64,
    pub usage: String,
    pub book: String,
    pub definition: Option<String>,
}

pub fn detect() -> Vec<PathBuf> {
    sysinfo::Disks::new_with_refreshed_list()
        .iter()
        .map(|disk| disk.mount_point().join("system/vocabulary/vocab.db"))
        .filter(|path| path.is_file())
        .collect()
}

#[derive(Default)]
pub struct Scanner {
    seen: HashSet<PathBuf>,
}
impl Scanner {
    pub fn scan(&mut self, dir: &Path, paths: Vec<PathBuf>) -> Result<(bool, Option<usize>)> {
        self.seen.retain(|p| paths.contains(p));
        let mut added = None;
        for path in &paths {
            if !self.seen.contains(path) {
                let n = import(dir, path)?;
                self.seen.insert(path.clone());
                added = Some(added.unwrap_or(0) + n);
            }
        }
        Ok((!paths.is_empty(), added))
    }
}

fn open(dir: &Path) -> Result<Connection> {
    fs::create_dir_all(dir)?;
    let db = Connection::open(dir.join("library.sqlite"))?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS entries(
 word TEXT, lang TEXT, stamp INTEGER, usage TEXT, book TEXT, PRIMARY KEY(word,lang));
 CREATE TABLE IF NOT EXISTS definitions(word TEXT,lang TEXT,definition TEXT NOT NULL,PRIMARY KEY(word,lang));
 CREATE TABLE IF NOT EXISTS preferences(id INTEGER PRIMARY KEY,provider TEXT,model TEXT)",
    )?;
    Ok(db)
}
pub fn list(dir: &Path) -> Result<Vec<Word>> {
    let db = open(dir)?;
    let mut query = db.prepare(
        "SELECT word,lang,stamp,usage,book,definition FROM entries LEFT JOIN definitions USING(word,lang) ORDER BY stamp DESC,word COLLATE NOCASE",
    )?;
    let rows = query.query_map([], |r| {
        Ok(Word {
            word: r.get(0)?,
            lang: r.get(1)?,
            time: r.get(2)?,
            usage: r.get(3)?,
            book: r.get(4)?,
            definition: r.get(5)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn import(dir: &Path, path: &Path) -> Result<usize> {
    fs::create_dir_all(dir)?;
    let tmp = tempfile::tempdir_in(dir)?;
    let snapshot = tmp.path().join("vocab.db");
    fs::copy(path, &snapshot)?;
    let source = Connection::open_with_flags(snapshot, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    source.execute_batch("PRAGMA trusted_schema=OFF")?;
    let mut query = source.prepare(
        "SELECT trim(w.word),coalesce(w.lang,''),coalesce(l.timestamp,w.timestamp,0),
 coalesce(l.usage,''),coalesce(b.title,'')
 FROM words w LEFT JOIN lookups l ON w.id=l.word_key
 LEFT JOIN book_info b ON b.id=l.book_key WHERE trim(w.word)<>''",
    )?;
    let mut db = open(dir)?;
    let tx = db.transaction()?;
    let count = || tx.query_row("SELECT count(*) FROM entries", [], |r| r.get::<_, usize>(0));
    let before = count()?;
    {
        let mut insert = tx.prepare(
            "INSERT INTO entries VALUES(?,?,?,?,?)
 ON CONFLICT(word,lang) DO UPDATE SET stamp=excluded.stamp, usage=excluded.usage, book=excluded.book
 WHERE excluded.stamp>entries.stamp",
        )?;
        let mut rows = query.query([])?;
        while let Some(r) = rows.next()? {
            insert.execute(params![
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?
            ])?;
        }
    }
    let added = count()? - before;
    tx.commit()?;
    Ok(added)
}

#[test]
fn attachment_cycle() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("vocab.db");
    let db = Connection::open(&file)?;
    db.execute_batch(
        "CREATE TABLE words(id,word,lang,timestamp);
 CREATE TABLE lookups(word_key,book_key,timestamp,usage);
 CREATE TABLE book_info(id,title);
 INSERT INTO words VALUES(1,'fern','en',1);
 INSERT INTO book_info VALUES(2,'Woods');
 INSERT INTO lookups VALUES(1,2,2,'old'),(1,2,3,'new')",
    )?;
    let mut scanner = Scanner::default();
    let root = dir.path();
    assert_eq!(scanner.scan(root, vec![file.clone()])?, (true, Some(1)));
    assert_eq!(scanner.scan(root, vec![file.clone()])?, (true, None));
    assert_eq!(scanner.scan(root, vec![])?, (false, None));
    db.execute_batch("INSERT INTO words VALUES(2,'fern','de',4)")?;
    assert_eq!(scanner.scan(root, vec![file])?, (true, Some(1)));
    let words = list(root)?;
    assert_eq!(words.len(), 2);
    assert_eq!(words[1].usage, "new");
    assert_eq!(words[1].book, "Woods");
    assert!(import(root, &root.join("library.sqlite")).is_err());
    assert_eq!(list(root)?.len(), 2);
    Ok(())
}
