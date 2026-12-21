mod arith;
mod step;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tnum {
    pub v: u64, // value
    pub m: u64, // mask
}

impl Tnum {
    pub fn is_member(self, concrete_value: u64) -> bool {
        (concrete_value & (!self.m)) == self.v
    }

    pub fn is_well_formed(self) -> bool {
        self.v & self.m == 0
    }
}
