use crate::tnum::Tnum;

#[derive(Debug, Clone, Copy)]
pub struct RegState {
    pub u64_bounds: (u64, u64),
    pub s64_bounds: (i64, i64),
    pub u32_bounds: (u32, u32),
    pub s32_bounds: (i32, i32),
    pub t: Tnum
}

impl RegState {
    pub fn well_formed(&self) -> bool {
        self.u64_bounds.0 <= self.u64_bounds.1
        && self.s64_bounds.0 <= self.s64_bounds.1
        && self.u32_bounds.0 <= self.u32_bounds.1
        && self.s32_bounds.0 <= self.s32_bounds.1
        && self.t.is_well_formed()
    }

    pub fn contains(&self, x: u64) -> bool {
        let signed64 = x as i64;
        let unsigned32 = x as u32;
        let signed32 = unsigned32 as i32;

        self.u64_bounds.0 <= x && x <= self.u64_bounds.1
        && self.s64_bounds.0 <= signed64
        && signed64 <= self.s64_bounds.1
        && self.u32_bounds.0 <= unsigned32
        && unsigned32 <= self.u32_bounds.1
        && self.s32_bounds.0 <= signed32
        && signed32 <= self.s32_bounds.1
        && self.t.is_member(x)
    }
}