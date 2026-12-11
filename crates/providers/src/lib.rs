#![forbid(unsafe_code)]
// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::unimplemented,
        clippy::todo,
        clippy::unreachable
    )
)]

pub mod credentials;
pub mod crypto;
pub mod crypto_names;
pub mod market;
pub mod reference;
pub mod settings;
pub mod shared_stream;
pub mod options;
