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
    // v3: kararlı global kimlik (uid) + updated_at (ileride alan düzeyinde eşitleme için hazırlık),
    // büyüme ölçümleri ve aşı sonrası tepki günlüğü. Mevcut satırların uid değeri
    // `after_migration` içinde (Rust, getrandom) doldurulur; UNIQUE indeks NULL'lara izin verir.
    "
    ALTER TABLE children ADD COLUMN uid TEXT;
    ALTER TABLE children ADD COLUMN updated_at TEXT;
    ALTER TABLE doses    ADD COLUMN uid TEXT;
    ALTER TABLE doses    ADD COLUMN updated_at TEXT;
    ALTER TABLE contacts ADD COLUMN uid TEXT;
    ALTER TABLE contacts ADD COLUMN updated_at TEXT;
    UPDATE children SET updated_at = created_at;
    UPDATE contacts SET updated_at = created_at;
    UPDATE doses SET updated_at = (SELECT created_at FROM children WHERE children.id = doses.child_id);
    CREATE UNIQUE INDEX uq_children_uid ON children(uid);
    CREATE UNIQUE INDEX uq_doses_uid ON doses(uid);
    CREATE UNIQUE INDEX uq_contacts_uid ON contacts(uid);
    CREATE TABLE growth (
        id          INTEGER PRIMARY KEY AUTOINCREMENT,
        uid         TEXT UNIQUE NOT NULL,
        child_id    INTEGER NOT NULL REFERENCES children(id) ON DELETE CASCADE,
        measured_on TEXT NOT NULL CHECK (length(measured_on) = 10),
        weight_g    INTEGER,
        length_mm   INTEGER,
        head_mm     INTEGER,
        note        TEXT CHECK (note IS NULL OR length(note) <= 500),
        created_at  TEXT NOT NULL,
        updated_at  TEXT NOT NULL,
        CHECK (weight_g IS NOT NULL OR length_mm IS NOT NULL OR head_mm IS NOT NULL)
    );
    CREATE INDEX idx_growth_child ON growth(child_id, measured_on);
    CREATE TABLE reactions (
        id          INTEGER PRIMARY KEY AUTOINCREMENT,
        uid         TEXT UNIQUE NOT NULL,
        child_id    INTEGER NOT NULL REFERENCES children(id) ON DELETE CASCADE,
        dose_id     INTEGER REFERENCES doses(id) ON DELETE SET NULL,
        observed_on TEXT NOT NULL CHECK (length(observed_on) = 10),
        fever_c10   INTEGER,
        symptoms    TEXT NOT NULL DEFAULT '',
        note        TEXT CHECK (note IS NULL OR length(note) <= 500),
        created_at  TEXT NOT NULL,
        updated_at  TEXT NOT NULL
    );
    CREATE INDEX idx_reactions_child ON reactions(child_id, observed_on);
    -- Fotoğraflar değişmezdir (yalnızca not/tarih/sıra güncellenir). 'etiket' için dose_id zorunluluğu
    -- Rust'ta denetlenir (doz silinince ON DELETE SET NULL bir CHECK ile çakışmasın diye).
    CREATE TABLE photos (
        id             INTEGER PRIMARY KEY AUTOINCREMENT,
        uid            TEXT UNIQUE NOT NULL,
        child_id       INTEGER NOT NULL REFERENCES children(id) ON DELETE CASCADE,
        dose_id        INTEGER REFERENCES doses(id) ON DELETE SET NULL,
        kind           TEXT NOT NULL CHECK (kind IN ('kart','etiket','profil')),
        taken_on       TEXT NOT NULL CHECK (length(taken_on) = 10),
        sort_order     INTEGER NOT NULL DEFAULT 0,
        note           TEXT CHECK (note IS NULL OR length(note) <= 500),
        sha256         TEXT NOT NULL CHECK (length(sha256) = 64),
        file_name      TEXT NOT NULL,
        sync_file_name TEXT NOT NULL,
        created_at     TEXT NOT NULL,
        updated_at     TEXT NOT NULL
    );
    CREATE UNIQUE INDEX uq_photos_profile ON photos(child_id) WHERE kind = 'profil';
    CREATE INDEX idx_photos_child ON photos(child_id, sort_order);
    ",
    // v4: aile eşitlemesi (sunucusuz, dosya ile). Eşitlenmeyen yerel durum `sync_state`'te
    // (aile anahtarı, cihaz kimliği, sayaçlar); yedek dosyasına girmez, yedek geri yüklemesi silmez.
    "
    CREATE TABLE sync_state (
        key   TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );
    CREATE TABLE ops (
        device_id TEXT    NOT NULL,
        seq       INTEGER NOT NULL,
        hlc       INTEGER NOT NULL,
        tbl       TEXT    NOT NULL,
        row_uid   TEXT    NOT NULL,
        field     TEXT    NOT NULL,
        value     TEXT    NOT NULL,
        PRIMARY KEY (device_id, seq)
    ) WITHOUT ROWID;
    CREATE INDEX idx_ops_row ON ops(tbl, row_uid);
    CREATE TABLE field_clock (
        tbl       TEXT    NOT NULL,
        row_uid   TEXT    NOT NULL,
        field     TEXT    NOT NULL,
        hlc       INTEGER NOT NULL,
        device_id TEXT    NOT NULL,
        PRIMARY KEY (tbl, row_uid, field)
    ) WITHOUT ROWID;
    CREATE TABLE tombstones (
        tbl     TEXT    NOT NULL,
        row_uid TEXT    NOT NULL,
        hlc     INTEGER NOT NULL,
        PRIMARY KEY (tbl, row_uid)
    ) WITHOUT ROWID;
    CREATE TABLE peer_vv (
        device_id TEXT PRIMARY KEY,
        name      TEXT NOT NULL,
        vv        TEXT NOT NULL,
        last_sync TEXT
    );
    CREATE TABLE peer_blobs (
        device_id TEXT NOT NULL,
        sha256    TEXT NOT NULL,
        PRIMARY KEY (device_id, sha256)
    ) WITHOUT ROWID;
    CREATE TABLE uid_alias (
        old_uid TEXT PRIMARY KEY,
        new_uid TEXT NOT NULL
    ) WITHOUT ROWID;
    -- Uygulanamayan (ebeveyni/görüntüsü eksik ya da kullanıcı onayı bekleyen) satırlar; op'ların
    -- kendisi `ops` içindedir, burada yalnızca yeniden denenecek satır anahtarı ve neden tutulur.
    CREATE TABLE pending_ops (
        tbl     TEXT NOT NULL,
        row_uid TEXT NOT NULL,
        reason  TEXT NOT NULL,
        PRIMARY KEY (tbl, row_uid)
    ) WITHOUT ROWID;
    ",
    // Çocuğun aşı takviminin ülkesi; eski kayıtlar Türkiye.
    "ALTER TABLE children ADD COLUMN country TEXT NOT NULL DEFAULT 'TR';",
];

/// Kararlı global kimlik: 16 rastgele bayt, UUID v4 bit düzeni, 32 karakter küçük harfli onaltılık.
pub fn new_uid() -> String {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("işletim sistemi rastgelelik kaynağı yok");
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// `uid` biçimi: tam 32 küçük harfli onaltılık karakter.
pub fn is_valid_uid(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Sürüme özel, SQL ile yapılamayan adımlar (aynı transaction içinde).
fn after_migration(tx: &rusqlite::Transaction, version: usize) -> AppResult<()> {
    if version == 3 {
        for table in ["children", "doses", "contacts"] {
            let ids: Vec<i64> = {
                let mut st = tx.prepare(&format!("SELECT id FROM {table} WHERE uid IS NULL"))?;
                let rows = st.query_map([], |r| r.get(0))?.collect::<Result<Vec<_>, _>>()?;
                rows
            };
            for id in ids {
                tx.execute(&format!("UPDATE {table} SET uid=?1 WHERE id=?2"), rusqlite::params![new_uid(), id])?;
            }
        }
    }
    Ok(())
}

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
        after_migration(&tx, i + 1)?;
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
        assert_eq!(v, LATEST_VERSION);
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
    fn migrates_v2_to_v3_preserving_data() {
        let mut c = Connection::open_in_memory().unwrap();
        configure(&c).unwrap();
        c.execute_batch(MIGRATIONS[0]).unwrap();
        c.execute_batch(MIGRATIONS[1]).unwrap();
        c.execute_batch("PRAGMA user_version = 2").unwrap();
        c.execute("INSERT INTO children(name,birth_date,color,created_at) VALUES('Defne','2024-01-01',3,'2024-01-02T00:00:00Z')", []).unwrap();
        c.execute("INSERT INTO children(name,birth_date,color,created_at) VALUES('Ali','2023-01-01',1,'2024-01-03T00:00:00Z')", []).unwrap();
        c.execute("INSERT INTO doses(child_id,vaccine_code,dose_label,due_date,schedule_version) VALUES(1,'BCG','1. doz','2024-03-01','v')", []).unwrap();
        c.execute("INSERT INTO contacts(name,role,created_at) VALUES('Dr. A','aile_hekimi','2024-01-04T00:00:00Z')", []).unwrap();
        migrate(&mut c).unwrap();
        let v: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(v, LATEST_VERSION);
        // veri korunur
        let (name, birth): (String, String) = c
            .query_row("SELECT name,birth_date FROM children WHERE id=1", [], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap();
        assert_eq!((name.as_str(), birth.as_str()), ("Defne", "2024-01-01"));
        // uid dolduruldu, geçerli ve benzersiz; updated_at created_at'ten geldi
        for t in ["children", "doses", "contacts"] {
            let uids: Vec<String> = c
                .prepare(&format!("SELECT uid FROM {t}")).unwrap()
                .query_map([], |r| r.get(0)).unwrap().collect::<Result<_, _>>().unwrap();
            assert!(!uids.is_empty() && uids.iter().all(|u| is_valid_uid(u)), "{t}");
            let set: std::collections::HashSet<_> = uids.iter().collect();
            assert_eq!(set.len(), uids.len());
            let nulls: i64 = c.query_row(&format!("SELECT count(*) FROM {t} WHERE updated_at IS NULL"), [], |r| r.get(0)).unwrap();
            assert_eq!(nulls, 0);
        }
        let up: String = c.query_row("SELECT updated_at FROM children WHERE id=2", [], |r| r.get(0)).unwrap();
        assert_eq!(up, "2024-01-03T00:00:00Z");
        // UNIQUE indeks çalışır
        assert!(c.execute("UPDATE children SET uid=(SELECT uid FROM children WHERE id=1) WHERE id=2", []).is_err());
        // yeni tablolar: CHECK, CASCADE, SET NULL
        let uid = new_uid();
        assert!(c.execute("INSERT INTO growth(uid,child_id,measured_on,created_at,updated_at) VALUES(?1,1,'2024-02-01','x','x')", [&uid]).is_err());
        c.execute("INSERT INTO growth(uid,child_id,measured_on,weight_g,created_at,updated_at) VALUES(?1,1,'2024-02-01',4500,'x','x')", [&uid]).unwrap();
        c.execute("INSERT INTO reactions(uid,child_id,dose_id,observed_on,created_at,updated_at) VALUES(?1,1,1,'2024-03-02','x','x')", [new_uid()]).unwrap();
        c.execute("DELETE FROM doses WHERE id=1", []).unwrap();
        let d: Option<i64> = c.query_row("SELECT dose_id FROM reactions", [], |r| r.get(0)).unwrap();
        assert_eq!(d, None);
        // fotoğraflar: tek profil, SET NULL, CASCADE
        let ph = |kind: &str, dose: Option<i64>| {
            c.execute(
                "INSERT INTO photos(uid,child_id,dose_id,kind,taken_on,sha256,file_name,sync_file_name,created_at,updated_at)
                 VALUES(?1,1,?2,?3,'2024-02-01',?4,'a.jpg','b.jpg','x','x')",
                rusqlite::params![new_uid(), dose, kind, "0".repeat(64)],
            )
        };
        ph("profil", None).unwrap();
        assert!(ph("profil", None).is_err()); // ikinci profil olamaz
        assert!(ph("hack", None).is_err());
        c.execute("INSERT INTO doses(child_id,vaccine_code,dose_label,due_date,schedule_version) VALUES(1,'KKK','1. doz','2025-01-01','v')", []).unwrap();
        ph("etiket", Some(2)).unwrap();
        c.execute("DELETE FROM doses WHERE id=2", []).unwrap();
        let d: Option<i64> = c.query_row("SELECT dose_id FROM photos WHERE kind='etiket'", [], |r| r.get(0)).unwrap();
        assert_eq!(d, None);
        c.execute("DELETE FROM children WHERE id=1", []).unwrap();
        let n: i64 = c.query_row("SELECT (SELECT count(*) FROM growth)+(SELECT count(*) FROM reactions)+(SELECT count(*) FROM photos)", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 0);
    }

    #[test]
    fn uid_format() {
        let (a, b) = (new_uid(), new_uid());
        assert!(is_valid_uid(&a) && a != b);
        assert_eq!(&a[12..13], "4");
        assert!(!is_valid_uid("ABC") && !is_valid_uid(&a.to_uppercase()));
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
