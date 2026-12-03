//! SQLite bağlantısı ve sürümlü migration (`PRAGMA user_version`).

use crate::error::{AppError, AppResult};
use rusqlite::Connection;
use std::path::Path;
use std::sync::Mutex;

pub struct Db(pub Mutex<Connection>);

impl Db {
    pub fn conn(&self) -> AppResult<std::sync::MutexGuard<'_, Connection>> {
        self.0
            .lock()
            .map_err(|_| AppError::internal("veritabanı kilidi bozuk"))
    }
}

/// Migration listesi; indeks+1 = hedef `user_version`. Yalnızca sona ekleyin.
const MIGRATIONS: &[&str] = &[
    // v1
    "
    CREATE TABLE children (
        id          INTEGER PRIMARY KEY AUTOINCREMENT,
        name        TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 60),
        birth_date  TEXT NOT NULL CHECK (length(birth_date) = 10),
        gender      TEXT CHECK (gender IS NULL OR gender IN ('k','e')),
        color       INTEGER NOT NULL DEFAULT 0 CHECK (color BETWEEN 0 AND 15),
        photo_path  TEXT,
        created_at  TEXT NOT NULL
    );
    CREATE TABLE doses (
        id               INTEGER PRIMARY KEY AUTOINCREMENT,
        child_id         INTEGER NOT NULL REFERENCES children(id) ON DELETE CASCADE,
        vaccine_code     TEXT NOT NULL,
        custom_name      TEXT,
        dose_label       TEXT NOT NULL,
        due_date         TEXT NOT NULL CHECK (length(due_date) = 10),
        status           TEXT NOT NULL DEFAULT 'planned'
                         CHECK (status IN ('planned','done','postponed','skipped')),
        done_date        TEXT,
        place            TEXT,
        lot_no           TEXT,
        note             TEXT,
        is_custom        INTEGER NOT NULL DEFAULT 0 CHECK (is_custom IN (0,1)),
        schedule_version TEXT NOT NULL
    );
    CREATE INDEX idx_doses_child ON doses(child_id, due_date);
    CREATE INDEX idx_doses_status_due ON doses(status, due_date);
    CREATE UNIQUE INDEX uq_doses_catalog ON doses(child_id, vaccine_code, dose_label)
        WHERE is_custom = 0;
    CREATE TABLE settings (
        key   TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );
    ",
    // v2: doktor/aile hekimi kayıtları ve çocuğa bağlı doktor
    "
    CREATE TABLE contacts (
        id         INTEGER PRIMARY KEY AUTOINCREMENT,
        name       TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 80),
        role       TEXT NOT NULL CHECK (role IN ('aile_hekimi','cocuk_doktoru','diger')),
        phone      TEXT,
        email      TEXT,
        note       TEXT CHECK (note IS NULL OR length(note) <= 200),
        created_at TEXT NOT NULL
    );
    ALTER TABLE children ADD COLUMN doctor_id INTEGER REFERENCES contacts(id) ON DELETE SET NULL;
    ",
];

pub const LATEST_VERSION: i64 = MIGRATIONS.len() as i64;

pub fn configure(conn: &Connection) -> AppResult<()> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    // WAL bellek içi veritabanında "memory" döner; hata saymayız.
    let _: String = conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    Ok(())
}

pub fn migrate(conn: &mut Connection) -> AppResult<()> {
    let current: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if current > LATEST_VERSION {
        return Err(AppError::validation(
            "Veritabanı bu uygulamadan daha yeni bir sürümle oluşturulmuş. Lütfen uygulamayı güncelleyin.",
        ));
    }
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        // user_version parametre kabul etmez; değer kendi sabitimizden gelir.
        tx.execute_batch(&format!("PRAGMA user_version = {}", i + 1))?;
        tx.commit()?;
    }
    Ok(())
}

pub fn open(path: &Path) -> AppResult<Connection> {
    let mut conn = Connection::open(path)?;
    configure(&conn)?;
    migrate(&mut conn)?;
    Ok(conn)
}

#[cfg(test)]
pub fn open_memory() -> Connection {
    let mut conn = Connection::open_in_memory().unwrap();
    configure(&conn).unwrap();
    migrate(&mut conn).unwrap();
    conn
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_and_is_idempotent() {
        let mut c = open_memory();
        let v: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(v, LATEST_VERSION);
        migrate(&mut c).unwrap();
        let fk: i64 = c.query_row("PRAGMA foreign_keys", [], |r| r.get(0)).unwrap();
        assert_eq!(fk, 1);
        let n: i64 = c
            .query_row("SELECT count(*) FROM sqlite_master WHERE name IN ('children','doses','settings')", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 3);
    }

    #[test]
    fn migrates_v1_to_v2_preserving_data() {
        let mut c = Connection::open_in_memory().unwrap();
        configure(&c).unwrap();
        // Gerçek bir v1 veritabanı: yalnızca ilk migration + user_version=1.
        c.execute_batch(MIGRATIONS[0]).unwrap();
        c.execute_batch("PRAGMA user_version = 1").unwrap();
        c.execute("INSERT INTO children(name,birth_date,color,created_at) VALUES('Defne','2024-01-01',3,'x')", []).unwrap();
        c.execute("INSERT INTO doses(child_id,vaccine_code,dose_label,due_date,schedule_version) VALUES(1,'BCG','1. doz','2024-03-01','v')", []).unwrap();
        c.execute("INSERT INTO settings(key,value) VALUES('theme','dark')", []).unwrap();
        migrate(&mut c).unwrap();
        let v: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(v, 2);
        let (name, doc): (String, Option<i64>) = c
            .query_row("SELECT name, doctor_id FROM children WHERE id=1", [], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap();
        assert_eq!((name.as_str(), doc), ("Defne", None));
        let n: i64 = c.query_row("SELECT count(*) FROM doses", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 1);
        // contacts tablosu çalışır, CHECK ve ON DELETE SET NULL geçerli
        c.execute("INSERT INTO contacts(name,role,created_at) VALUES('Dr. A','aile_hekimi','x')", []).unwrap();
        assert!(c.execute("INSERT INTO contacts(name,role,created_at) VALUES('B','hacker','x')", []).is_err());
        c.execute("UPDATE children SET doctor_id=1", []).unwrap();
        c.execute("DELETE FROM contacts WHERE id=1", []).unwrap();
        let doc: Option<i64> = c.query_row("SELECT doctor_id FROM children", [], |r| r.get(0)).unwrap();
        assert_eq!(doc, None);
    }

    #[test]
    fn rejects_newer_db() {
        let mut c = Connection::open_in_memory().unwrap();
        c.pragma_update(None, "user_version", LATEST_VERSION + 1).unwrap();
        assert!(migrate(&mut c).is_err());
    }

    #[test]
    fn file_db_uses_wal_and_cascade() {
        let dir = std::env::temp_dir().join(format!("asi-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.db");
        {
            let c = open(&p).unwrap();
            let mode: String = c.query_row("PRAGMA journal_mode", [], |r| r.get(0)).unwrap();
            assert_eq!(mode, "wal");
            c.execute("INSERT INTO children(name,birth_date,color,created_at) VALUES('a','2020-01-01',0,'x')", []).unwrap();
            c.execute("INSERT INTO doses(child_id,vaccine_code,dose_label,due_date,schedule_version) VALUES(1,'BCG','1. doz','2020-03-01','v')", []).unwrap();
            c.execute("DELETE FROM children WHERE id=1", []).unwrap();
            let n: i64 = c.query_row("SELECT count(*) FROM doses", [], |r| r.get(0)).unwrap();
            assert_eq!(n, 0);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
