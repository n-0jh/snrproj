//! AES-256-GCM authenticated encryption and decryption.

use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm,
    Nonce,
};

use alloc::vec::Vec;

use crate::{SecureLinkError, NONCE_LEN, TAG_LEN};  //The crate keyword refers to the root of our current Rust library, which is lib.rs.



// Packet format: [authenticated header][12-byte nonce][ciphertext][16-byte tag].
pub fn encrypt_packet( plaintext: &[u8], key: &[u8; 32], header: &[u8], nonce_bytes: &[u8; 12]) -> Result<Vec<u8>, SecureLinkError>
{
    if header.is_empty() 
    { 
        return Err(SecureLinkError::InvalidHeader);
    }


    let cipher = Aes256Gcm::new_from_slice(key).expect("32-byte AES key"); //Initialize the AES-256-GCM cipher

    // Encrypt the ACK and authenticate the header.
    let encrypted = cipher.encrypt(
        Nonce::from_slice(nonce_bytes),
        Payload 
        { 
            msg: plaintext, // encyrpted
            aad: header
        },
    ).map_err(|_| SecureLinkError::EncryptionFailed)?;

    // [marker][version][direction][nonce][ciphertext][tag]
    //-------------HEADER-------//
    let mut packet = Vec::with_capacity(header.len() + NONCE_LEN + encrypted.len());
    packet.extend_from_slice(header);
    packet.extend_from_slice(nonce_bytes);
    packet.extend_from_slice(&encrypted);
    Ok(packet)
}

pub fn decrypt_packet( packet: &[u8], key: &[u8; 32], expected_header: &[u8] ) -> Result<Vec<u8>, SecureLinkError>
{
    if expected_header.is_empty()
    { 
        return Err(SecureLinkError::InvalidHeader);
    }

    let header_len = expected_header.len();


    if packet.len() < header_len + NONCE_LEN + TAG_LEN
    {
        return Err(SecureLinkError::InvalidPacket);
    }

    let (header, rest) = packet.split_at(header_len);
    if header != expected_header 
    { 
        return Err(SecureLinkError::InvalidHeader);
    }

    let (nonce, ciphertext_and_tag) = rest.split_at(NONCE_LEN);

    let cipher = Aes256Gcm::new_from_slice(key).expect("32-byte AES key");  //Initialize the AES-256-GCM cipher

    return cipher.decrypt // return plain text if succesful 
    (
        Nonce::from_slice(nonce),
        Payload 
        { 
            msg: ciphertext_and_tag,
            aad: header
        },
    ).map_err(|_| SecureLinkError::AuthenticationFailed)
}