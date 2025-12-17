use crate::address::Address;

/// Fixed-size RAM (size decided by `ADDRESS_BITS`) stored on the heap.
/// `ADDRESS_BITS = N` means the address space has `2^N` bytes.
/// Example: CHIP-8 uses N = 12 which means 4096 bytes (4KB).
/// We use `Box<[u8]>` instead of `Vec<u8>` to make the size invariant.
/// Bytes can be mutated, but can't be accidentally pushed/poped or resized.
pub struct Memory<const ADDRESS_BITS: u32> {
    bytes: Box<[u8]>
}


impl<const ADDRESS_BITS: u32> Memory<ADDRESS_BITS> {
    /// Create zero-initialized memory of size `2^N` bytes.
    pub fn new() -> Self {
        // The size here is the number of distinct addresses.
        // Address::mask already handles safe masking for us.
        let size = (Address::<ADDRESS_BITS>::mask() as usize) + 1;
        Self {
            bytes: vec![0u8; size].into_boxed_slice(),
        }
    }

    pub fn size(&self) -> usize {
        self.bytes.len()
    }

    pub fn read8(&self, address: Address<ADDRESS_BITS>) -> u8 {
        self.bytes[address.as_usize()]
    }

    pub fn write8(&mut self, address: Address<ADDRESS_BITS>, value: u8) {
        self.bytes[address.as_usize()] = value
    }

    /// Read a 16-bit big-endian value starting at `address`.
    /// Two consecutive bytes are combined into a single `u16`:
    ///    - the first byte provides the high 8 bits
    ///    - the second byte provides the low 8 bits
    /// The high byte is shifted left by 8 bits to make room,
    /// then the low byte is merged in using a bitwise OR.
    /// high << 8  -> [hhhhhhhh][00000000]
    /// low        -> [00000000][llllllll]
    /// OR       -> [hhhhhhhh][llllllll]
    pub fn read16_be(&self, address: Address<ADDRESS_BITS>) -> u16 {
        let high = self.read8(address) as u16;
        let low = self.read8(address.wrapping_add(1)) as u16;
        (high << 8) | low
    }

    /// Load a slice of bytes into memory starting at `address`.
    /// TODO(Issam): Replace `()` with a proper typed error once we have an error type.
    pub fn load(&mut self, address: Address<ADDRESS_BITS>, data: &[u8]) -> Result<(), ()> {
        let start = address.as_usize();
        let end = start + data.len();
        
        if end > self.size() {
            return Err(());
        }

        self.bytes[start..end].copy_from_slice(data);
        Ok(())
    }

    pub fn raw(&self) -> &[u8] {
        &self.bytes
    }
}


