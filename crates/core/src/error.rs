use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Ошибка ввода-вывода: {0}")]
    Io(#[from] std::io::Error),
    #[error("Ошибка JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Ошибка TOML: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("Ядро OneCord не инициализировано")]
    NotInitialized,
    #[error("Внутренняя блокировка повреждена")]
    LockPoisoned,
}

pub type CoreResult<T> = Result<T, CoreError>;
