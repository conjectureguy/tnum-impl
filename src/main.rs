#[derive(Debug, Clone, Copy, PartialEq)]
struct Tnum {
    v: u64, // value
    m: u64, // mask
}

fn member(concrete_value: u64, abstract_tnum: Tnum) -> bool {
    (concrete_value & (!abstract_tnum.m)) == abstract_tnum.v
}

fn well_formed(abstract_tnum: Tnum) -> bool {
    abstract_tnum.v & abstract_tnum.m == 0
}

fn tnum_add(p: Tnum, q: Tnum) -> Tnum {
    assert!(
        well_formed(p) && well_formed(q),
        "p and q are not well formed"
    );
    let min_possible_sum: u64 = p.v + q.v;
    let sum_of_masks: u64 = p.m + q.m;
    let max_possible_sum: u64 = min_possible_sum + sum_of_masks;
    let different_carry_locations_mask: u64 = min_possible_sum ^ max_possible_sum;
    let uncertain_bits: u64 = different_carry_locations_mask | p.m | q.m;
    let sum = Tnum {
        v: min_possible_sum & (!uncertain_bits),
        m: uncertain_bits,
    };
    sum
}

fn tnum_mult_quadratic(p: Tnum, mut q: Tnum) -> Tnum {
    assert!(
        well_formed(p) && well_formed(q),
        "p and q are not well formed"
    );
    let mut product = Tnum { v: 0, m: 0 };
    let mut count: u32 = 0;
    while ((q.v | q.m) > 0) {
        if ((q.m & 1) == 1) {
            let mult_row = Tnum {
                v: 0,
                m: (p.v | p.m) << count,
            };
            product = tnum_add(product, mult_row);
        } else if ((q.v & 1) == 1) {
            let mult_row = Tnum {
                v: p.v << count,
                m: p.m << count,
            };
            product = tnum_add(product, mult_row);
        }
        q.v >>= 1;
        q.m >>= 1;
        count += 1;
    }
    product
}

#[cfg(test)]
mod tests {
    use super::*;   // brings Tnum, tnum_add, etc. into scope

    #[test]
    fn add_example() {
        let p = Tnum { v: 0b1010, m: 0b0000 };
        let q = Tnum { v: 0b1001, m: 0b0010 };
    /*
        1010
       +10u1
        ----
       10uu1
    */
        assert_eq!(tnum_add(p, q), Tnum { v: 0b10001, m: 0b0110 });
    }

    #[test]
    fn mult_example() {
        let p = Tnum { v: 0b010, m: 0b100 };
        let q = Tnum { v: 0b001, m: 0b100 };
        assert_eq!(tnum_mult_quadratic(p, q), Tnum { v: 0b00010, m: 0b11100 });
    }
}
