/// Typed memory address with a type-level address width.
/// `ADDRESS_BITS` means: how many bits are used to represent an address.
/// If `ADDRESS_BITS = N`, then the address space is `2^N` bytes.
/// Max for ADDRESS_BITS will be set at u32::MAX.
/// Example: CHIP-8 uses 12-bit addresses -> 2^12 = 4096 bytes (4 KB).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Address<const ADDRESS_BITS: u32>(u32);


impl<const ADDRESS_BITS: u32> Address<ADDRESS_BITS> {
    pub fn new(raw: u32) -> Self {
        Self(raw & Self::mask())
    }

    /// Mask for truncating/wrapping addresses to `ADDRESS_BITS`.
    /// NOTE: Shifting by 32 bits is invalid, so for `ADDRESS_BITS` >= 32 we return the max.
    pub fn mask() -> u32 {
        if ADDRESS_BITS >= 32 {
            u32::MAX
        } else if ADDRESS_BITS == 0 {
            0
        } else {
            (1u32 << ADDRESS_BITS) - 1
        }
    }

    pub fn wrapping_add(self, delta: u32) -> Self {
        Self::new(self.0.wrapping_add(delta))
    }

    pub fn raw(self) -> u32 {
        self.0
    }

    pub fn as_usize(self) -> usize {
        self.0 as usize
    } 
}


#[cfg(test)]
mod tests {
    use super::Address;

    #[test]
    fn chip8_mask_is_12_bits() {
        type TypeA = Address<12>;
        assert_eq!(TypeA::mask(), 0x0FFF);
    }

    #[test]
    fn new_masks() {
        type TypeA = Address<12>;
        assert_eq!(TypeA::new(0x0FFF).raw(), 0x0FFF);
    }

    #[test]
    fn wrapping_works_when_adding() {
        type TypeA = Address<12>;
        assert_eq!(TypeA::new(0x0FFF).wrapping_add(1).raw(), 0);
    }


    #[test]
    fn bit_32_behaves_correctly() {
        type TypeA = Address<32>;
        assert_eq!(TypeA::mask(), u32::MAX);
        assert_eq!(TypeA::new(0xDEAD_BEEF).raw(), 0xDEAD_BEEF);
    }
}
