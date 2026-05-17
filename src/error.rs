use thiserror::Error;

#[derive(Debug, Error)]
pub enum MarkovError {
    #[error("order must be at least 1")]
    InvalidOrder,

    #[error("input is too short for order {order}: need at least {needed} tokens, got {got}")]
    InputTooShort {
        order: usize,
        needed: usize,
        got: usize,
    },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, MarkovError>;
