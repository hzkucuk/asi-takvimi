//! Uygulama hata türü. Kullanıcıya yalnızca güvenli mesaj gösterilir (Türkçe metin, serileştirirken
//! `i18n::error_message` ile seçili dile çevrilir; `code` alanı dilden bağımsızdır);
//! iç hata ayrıntıları (SQL, dosya yolu vb.) sadece günlüğe yazılır.

use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Kullanıcı girdisi geçersiz; mesaj doğrudan gösterilebilir.
    #[error("{0}")]
    Validation(String),
    #[error("Kayıt bulunamadı.")]
    NotFound,
    /// Yedek dosyası/parola ile ilgili, kullanıcıya gösterilebilir hata.
    #[error("{0}")]
    Backup(String),
    /// Beklenmeyen iç hata. Ayrıntı yalnızca günlükte kalır.
    #[error("Beklenmeyen bir hata oluştu. Lütfen tekrar deneyin.")]
    Internal(String),
}

impl AppError {
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }
    pub fn backup(msg: impl Into<String>) -> Self {
        Self::Backup(msg.into())
    }
    pub fn internal(detail: impl std::fmt::Display) -> Self {
        let detail = detail.to_string();
        crate::gunluk::error(&format!("iç hata: {detail}"));
        Self::Internal(detail)
    }
    fn code(&self) -> &'static str {
        match self {
            Self::Validation(_) => "validation",
            Self::NotFound => "not_found",
            Self::Backup(_) => "backup",
            Self::Internal(_) => "internal",
        }
    }
}

impl Serialize for AppError {
    /// Ön yüze `{ code, message }` gider. `Internal` ayrıntısı asla serileştirilmez.
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut st = s.serialize_struct("AppError", 2)?;
        st.serialize_field("code", self.code())?;
        st.serialize_field("message", &crate::i18n::error_message(crate::i18n::current(), &self.to_string()))?;
        st.end()
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        match e {
            rusqlite::Error::QueryReturnedNoRows => Self::NotFound,
            other => Self::internal(other),
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        Self::internal(e)
    }
}

pub type AppResult<T> = Result<T, AppError>;
