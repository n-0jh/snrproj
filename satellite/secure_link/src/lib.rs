#![cfg_attr(not(feature = "std"),no_std)]

extern crate alloc;

//Declares which modules belong to the library
pub mod command;
pub mod counter;
pub mod crypto;
pub mod replay;

pub use crypto::{encrypt_packet, decrypt_packet};
pub use replay::ReplayWindow;


// 12-byte nonce + 16-byte tag
pub const NONCE_LEN: usize = 12;
pub const TAG_LEN: usize = 16;

#[derive(Debug)]
pub enum SecureLinkError 
{
    InvalidPacket,
    InvalidHeader,
    AuthenticationFailed,
    EncryptionFailed,
    CounterExhausted,
}




