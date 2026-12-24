//! Sliding-window replay protection.
//!
//! Tracks authenticated nonce counters and rejects duplicate
//! or excessively old packets.
//! Supports serialization for persistent replay storage.

use crate::SecureLinkError;


pub struct ReplayWindow 
{
    highest_counter: u64, //Stores the largest command nonce counter that has been accepted.
    seen_bitmap: u64, //A 64-bit number that tracks which counters within the sliding window have already been accepted.
    initialized: bool, //This tells us whether the replay window has accepted its first packet.
}

impl ReplayWindow 
{
    pub fn new() -> Self { //constructor , initializes an empty window.
        Self {
            highest_counter: 0,
            seen_bitmap: 0,
            initialized: false,
        }
    }



    pub fn check_and_update(&mut self, counter: u64) -> bool //A return value of true means the counter was accepted and recorded. false means it was rejected.
    {
        // First authenticated packet.
        if !self.initialized //If no counter has been accepted yet, Rust enters this block
        {
            self.highest_counter = counter;
            self.seen_bitmap = 1;
            self.initialized = true;
            return true;
        }

        // Case 1: Incoming counter is newer than our highest.
        if counter > self.highest_counter
        {
            let shift = counter - self.highest_counter; //Calculates how far forward the window must move.

            if shift >= 64 
            {
                self.seen_bitmap = 1;
            } 
            else
            {
                self.seen_bitmap = (self.seen_bitmap << shift) | 1; // shifts bitmap to accpet new seen number
            }

            self.highest_counter = counter;
            return true;
        }

        // Case 2: Incoming counter is equal to or below our highest.
        let difference = self.highest_counter - counter; //This tells us which bit represents counter

        // Outside the 64-packet window.Checks whether the incoming counter is too old.
        if difference >= 64 
        {
            return false;
        }

        let mask = 1u64 << difference; //shifts that bit left by the number of positions calculated earlier.

        // Already received this counter.Detect duplicate counters
        if self.seen_bitmap & mask != 0 {
            return false;
        }

        // New counter received out of order.
        self.seen_bitmap |= mask;
        true
    }


    pub fn to_bytes(&self) -> [u8; 17]
    {
        let mut bytes = [0u8; 17]; //Creates 17 bytes, initially set to zero.

        // Byte 0: Whether the window has been initialized.
        bytes[0] = if self.initialized { 1 } else { 0 };

        // Bytes 1-8: Highest accepted counter.
        bytes[1..9].copy_from_slice(&self.highest_counter.to_be_bytes());

        // Bytes 9-16: Bitmap of accepted counters.
        bytes[9..17].copy_from_slice(&self.seen_bitmap.to_be_bytes());

        return bytes
    } 


    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SecureLinkError> 
    {
        // Replay state must contain exactly 17 bytes.
        if bytes.len() != 17 {
            return Err(SecureLinkError::InvalidPacket);
        }

        // Byte 0 contains the initialized flag.
        let initialized = match bytes[0] {
            0 => false,
            1 => true,
            _ => return Err(SecureLinkError::InvalidPacket),
        };

        // Extract bytes 1-8 for the highest counter.
        let mut counter_bytes = [0u8; 8];
        counter_bytes.copy_from_slice(&bytes[1..9]);

        let highest_counter = u64::from_be_bytes(counter_bytes);

        // Extract bytes 9-16 for the bitmap.
        let mut bitmap_bytes = [0u8; 8];
        bitmap_bytes.copy_from_slice(&bytes[9..17]);

        let seen_bitmap = u64::from_be_bytes(bitmap_bytes);

        // Validate that the stored replay state is consistent.
        if initialized 
        {
            // Bit 0 must be set for the highest accepted counter.
            if seen_bitmap & 1 == 0 {
                return Err(SecureLinkError::InvalidPacket);
            }
        } 
        else 
        {
            // An uninitialized window must contain no accepted counters.
            if highest_counter != 0 || seen_bitmap != 0 {
                return Err(SecureLinkError::InvalidPacket);
            }
        }

        Ok(Self { //This code creates a new ReplayWindow struct using the values we extracted from the 17 bytes and returns it as a successful result.
            highest_counter,
            seen_bitmap,
            initialized,
        })
    }
}




#[cfg(all(test, feature = "std"))]
mod tests 
{
    use super::*;

    #[test]
    fn test_new_counter() {
        let mut window = ReplayWindow::new();

        assert!(window.check_and_update(10));
        assert!(window.check_and_update(11));
        assert!(window.check_and_update(12));
    }

    #[test]
    fn test_duplicate_counter() {
        let mut window = ReplayWindow::new();

        assert!(window.check_and_update(10));
        assert!(!window.check_and_update(10));
    }

    #[test]
    fn test_out_of_order_counter() {
        let mut window = ReplayWindow::new();

        assert!(window.check_and_update(10));
        assert!(window.check_and_update(12));

        // Counter 11 was skipped, so accept it.
        assert!(window.check_and_update(11));

        // But don't accept counter 11 twice.
        assert!(!window.check_and_update(11));
    }

    #[test]
    fn test_counter_too_old() {
        let mut window = ReplayWindow::new();

        assert!(window.check_and_update(10));
        assert!(window.check_and_update(100));

        // Counter 10 is now outside the window.
        assert!(!window.check_and_update(10));
    }


    #[test]
    fn test_replay_window_serialization() 
    {
        // Step 1: Create a new replay window.
        let mut window = ReplayWindow::new();

        // Step 2: Accept counters 10, 11, and 12.
        assert!(window.check_and_update(10));
        assert!(window.check_and_update(11));
        assert!(window.check_and_update(12));

        // Step 3: Convert the replay window into 17 bytes.
        let saved_bytes = window.to_bytes();

        // Step 4: Reconstruct the replay window from those bytes.
        let mut restored_window = ReplayWindow::from_bytes(&saved_bytes).unwrap();

        // Step 5: Previously accepted counters must be rejected.
        assert!(!restored_window.check_and_update(10));
        assert!(!restored_window.check_and_update(11));
        assert!(!restored_window.check_and_update(12));

        // Step 6: A new counter should still be accepted.
        assert!(restored_window.check_and_update(13));
    }
}