use crate::address::Address;
use crate::memory::Memory;


/// A small CPU core with a program counter and stack.
/// This struct is intentionally "dumb". 
/// It doesn't know about opcodes / display / input / timers.
/// `ADDRESS_BITS` defines the address space width (same as Memory).
/// TODO(Issam): Make the registers configurable as well.
pub struct Cpu<const ADDRESS_BITS: u32> {
    /// General-purpose registers (16 x 8-bit).
    pub v: [u8, 16],
    /// Index register (address-sized).
    pub i: Address<ADDRESS_BITS>,
    /// Program counter (address-sized).
    pub pc: Address<ADDRESS_BITS>,
    /// Stack pointer (number of entries in use).
    sp: u8,
    /// Call stack storing return addresses.
    stack: [Address<ADDRESS_BITS>; 16],
}

impl<const ADDRESS_BITS: u32> Cpu<ADDRESS_BITS> {
    pub fn new(start_address: Address<ADDRESS_BITS>) -> Self {
        Self {
            v: [0; 16],
            i: Address::new(0),
            pc: start_address,
            sp: 0,
            stack: [Address::new(0); 16],
        }
    }
    
    /// Fetch a word in big endian, without advancing program counter.
    pub fn fetch16_be(&self, memory: &Memory<ADDRESS_BITS>) -> u16 {
        memory.read16_be(self.pc)
    }

    /// Advance program counter by a delta with wrapping.
    pub fn advance_pc(&mut self, delta: u32) {
        self.pc = self.pc.wrapping_add(delta);
    }

    /// Push a return address onto the stack.
    /// TODO(Issam): Return typed erorr when we have an error type.
    pub fn push(&mut self, address: Address<ADDRESS_BITS>) -> Result<(), ()> {
        if self.sp >= self.stack.len() {
            return Err(());
        }

        self.stack[sp as usize] = address;
        self.sp += 1;
        Ok(())
    }

    /// Pop a return address from the stack.
    /// TODO(Issam): Return a typed erorr when we have an error type.
    pub fn pop(&mut self) -> Result<Address<ADDRESS_BITS>, ()> {
        if self.sp == 0 {
            return Err(());
        }
        self.sp -= 1;
        Ok(self.stack[self.sp as usize])
    }
}

