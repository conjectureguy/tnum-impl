struct Tnum {
    v : u64, // value
    m : u64  // mask
}

fn member(concrete_value : u64, abstract_tnum : Tnum) -> bool {
    (concrete_value & (!abstract_tnum.m)) == abstract_tnum.v
}

fn well_formed(abstract_tnum : Tnum) -> bool {
    abstract_tnum.v & abstract_tnum.m == 0
}

fn tnum_add(p : Tnum, q : Tnum) -> Tnum {
    let min_possible_sum: u64 = p.v + q.v;
    let sum_of_masks: u64 = p.m + q.m;
    let max_possible_sum: u64 = min_possible_sum + sum_of_masks;
    let different_carry_locations_mask: u64 = min_possible_sum ^ max_possible_sum;
    let uncertain_bits: u64 = different_carry_locations_mask | p.m | q.m;
    let sum = Tnum {
        v : min_possible_sum & (!uncertain_bits),
        m : uncertain_bits
    };
    sum
}

fn test_tnum_add() {
    let p = Tnum {
        v: 0b1010,
        m: 0b0000
    };
    let q = Tnum {
        v : 0b1001,
        m : 0b0010
    };
/*
    1010
   +10u1
    ----
   10uu1 
*/
    let sum = tnum_add(p, q);
    assert!(sum.v == 0b10001 && sum.m == 0b0110);
    println!("test_tnum_add passed.");
}


fn main() {
    test_tnum_add();
}