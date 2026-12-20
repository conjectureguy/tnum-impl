mod arith;
mod step;

pub use arith::{tnum_add, tnum_mult_cgo_paper, tnum_mult_quadratic};
pub use step::tnum_step;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tnum {
    pub v: u64, // value
    pub m: u64, // mask
}

pub fn is_member(concrete_value: u64, abstract_tnum: Tnum) -> bool {
    (concrete_value & (!abstract_tnum.m)) == abstract_tnum.v
}

pub fn well_formed(abstract_tnum: Tnum) -> bool {
    abstract_tnum.v & abstract_tnum.m == 0
}
