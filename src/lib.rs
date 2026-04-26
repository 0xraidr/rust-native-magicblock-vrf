//! On-chain program crate root. The Solana runtime loads this library and calls into
//! `entrypoint::process_instruction` (see `entrypoint` module).
//!
//! [Ephemeral Rollups](https://docs.magicblock.gg/) support uses [`ephemeral_rollups_sdk`].
#![forbid(unsafe_code)]

pub use ephemeral_rollups_sdk;
use solana_program::declare_id;

pub mod entrypoint;
pub mod error;
pub mod instructions;
pub mod processor;
pub mod state;
pub mod vrf_lite;

pub use processor::VrfInstruction;

declare_id!("ELajHfg4BFcoKrC7ARDKMmqoKQrZMbr88h3xAjy9PY4X");
