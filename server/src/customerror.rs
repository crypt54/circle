use thiserror::Error;

#[derive(Debug, Error)]
pub enum CustomError {
    #[error("client disconnected!")]
    ClientDisconnected(#[from] std::io::Error),

    #[error("wincode read error")]
    WincodeReadError(#[from] wincode::ReadError),

    #[error("wincode write error")]
    WincodeWriteError(#[from] wincode::WriteError),
}
