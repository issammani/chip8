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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::address::Address;

    #[test]
    fn size_matches_address_bits() {
        let mem: Memory<12> = Memory::new();
        assert_eq!(mem.size(), 4096);
    }

    #[test]
    fn write_read_roundtrip() {
        let mut memory = Memory::<12>::new();
        let address = Address::<12>::new(0x123);
        memory.write8(address, 0xAA);
        assert_eq!(memory.read8(address), 0xAA);
    }

    #[test]
    fn read16_be_combines_bytes() {
        let mut memory = Memory::<12>::new();
        let address = Address::<12>::new(0x123);
        memory.write8(address, 0x12);
        memory.write8(address.wrapping_add(1), 0x34);
        assert_eq!(memory.read16_be(address), 0x1234);
    }

    #[test]
    fn load_copies_data() {
        let mut memory = Memory::<12>::new();
        let address = Address::<12>::new(0x11);
        memory.load(address, &[1, 2, 3, 4]).unwrap();
        assert_eq!(memory.read8(address), 1);
        assert_eq!(memory.read8(address.wrapping_add(1)), 2);
        assert_eq!(memory.read8(address.wrapping_add(2)), 3);
        assert_eq!(memory.read8(address.wrapping_add(3)), 4);
    }

    #[test]
    fn load_out_of_bounds_erorrs() {
        let mut memory = Memory::<12>::new();
        // Only one byte left
        let address = Address::<12>::new(4095);
        let err = memory.load(address, &[1, 1, 1]).unwrap_err();
        assert_eq!(err, ());
    }

    #[test]
    fn one_byte_of_memory() {
        let memory = Memory::<0>::new();
        let address = Address::<0>::new(0);
        assert_eq!(memory.size(), 1);
        assert_eq!(memory.read8(address), 0);
    }

    #[test]
    fn bits32_creates_full_address_space() {
        // TODO(Issam): Find a smart way to test this. We don't want to allocate 4GB of memory in
        // tests :) !
    }
}
