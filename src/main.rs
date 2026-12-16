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

fn tnum_lshift(mut p: Tnum) -> Tnum {
    p.v <<= 1;
    p.m <<= 1;
    p
}

fn tnum_rshift(mut p: Tnum) -> Tnum {
    p.v >>= 1;
    p.m >>= 1;
    p
}

fn tnum_add(p: Tnum, q: Tnum) -> Tnum {
    assert!(
        well_formed(p) && well_formed(q),
        "p and q are not well formed"
    );
    let min_possible_sum: u64 = p.v.wrapping_add(q.v);
    let sum_of_masks: u64 = p.m.wrapping_add(q.m);
    let max_possible_sum: u64 = min_possible_sum.wrapping_add(sum_of_masks);
    let different_carry_locations_mask: u64 = min_possible_sum ^ max_possible_sum;
    let uncertain_bits: u64 = different_carry_locations_mask | p.m | q.m;
    let sum = Tnum {
        v: min_possible_sum & (!uncertain_bits),
        m: uncertain_bits,
    };
    sum
}

// Quadratic in bitwidth
fn tnum_mult_quadratic(p: Tnum, mut q: Tnum) -> Tnum {
    assert!(
        well_formed(p) && well_formed(q),
        "p or q is not well formed"
    );
    let mut product = Tnum { v: 0, m: 0 };
    let mut count: u32 = 0;
    while (q.v | q.m) > 0 {
        if (q.m & 1) == 1 {
            let mult_row = Tnum {
                v: 0,
                m: (p.v | p.m) << count,
            };
            product = tnum_add(product, mult_row);
        } else if (q.v & 1) == 1 {
            let mult_row = Tnum {
                v: p.v << count,
                m: p.m << count,
            };
            product = tnum_add(product, mult_row);
        }
        q = tnum_rshift(q);
        count += 1;
    }
    product
}

fn tnum_mult_cgo_paper(mut p: Tnum, mut q: Tnum) -> Tnum {
    assert!(
        well_formed(p) && well_formed(q),
        "p or q is not well formed"
    );
    let mut acc_v = Tnum { v: p.v.wrapping_mul(q.v), m: 0 };
    let mut acc_m = Tnum { v: 0, m : 0};
    while (p.m | p.v) > 0 {
        if (p.m & 1) == 1 {
            // unsure bit
            let mult_row = Tnum {
                v: 0,
                m: (q.v | q.m),
            };
            acc_m = tnum_add(acc_m, mult_row);
        }
        else if (p.v & 1) == 1 {
            let mult_row = Tnum {
                v: 0,
                m: q.m,
            };
            acc_m = tnum_add(acc_m, mult_row);
        }
        p = tnum_rshift(p);
        q = tnum_lshift(q);
    }
    acc_v = tnum_add(acc_v, acc_m);
    acc_v
}

fn main() {

}

#[cfg(test)]
mod tests {
    use super::*; // brings Tnum, tnum_add, etc. into scope

    #[test]
    fn add_example() {
        let p = Tnum {
            v: 0b1010,
            m: 0b0000,
        };
        let q = Tnum {
            v: 0b1001,
            m: 0b0010,
        };
        /*
            1010
           +10u1
            ----
           10uu1
        */
        assert_eq!(
            tnum_add(p, q),
            Tnum {
                v: 0b10001,
                m: 0b0110
            }
        );
    }

    #[test]
    fn mult_quadratic_example() {
        let p = Tnum { v: 0b010, m: 0b100 };
        let q = Tnum { v: 0b001, m: 0b100 };
        assert_eq!(
            tnum_mult_quadratic(p, q),
            Tnum {
                v: 0b00010,
                m: 0b11100
            }
        );
    }

    #[test]
    fn mult_cgo_paper_example() {
        let p = Tnum { v: 0b010, m: 0b100 };
        let q = Tnum { v: 0b001, m: 0b100 };
        assert_eq!(
            tnum_mult_cgo_paper(p, q),
            Tnum {
                v: 0b00010,
                m: 0b11100
            }
        );
    }

    /// All well-formed tnums whose value and mask fit in `bits` bits.
    fn all_tnums(bits: u32) -> Vec<Tnum> {
        let mut vec: Vec<Tnum> = Vec::new();
        for v in 0..(1 << bits) {
            for m in (0..(1 << bits)).filter(|&m| (v & m) == 0) {
                vec.push(Tnum {v: v, m: m});
            }
        }
        vec
    }

    /// Checks that for every pair of 4-bit tnums, every concrete product
    /// of their members is a member of the abstract product.
    fn check_mult_sound(mult: fn(Tnum, Tnum) -> Tnum) {
        let bits = 4;
        let tnums = all_tnums(bits);
        for &p in &tnums {
            for &q in &tnums {
                let r = mult(p, q);
                for x in (0..(1u64 << bits)).filter(|&x| member(x, p)) {
                    for y in (0..(1u64 << bits)).filter(|&y| member(y, q)) {
                        let z = x.wrapping_mul(y);
                        assert!(
                            member(z, r),
                            "unsound: {:?} * {:?} = {:?}, but {} * {} = {} is not a member",
                            p, q, r, x, y, z
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn mult_quadratic_sound_4bit() {
        check_mult_sound(tnum_mult_quadratic);
    }

    #[test]
    fn mult_cgo_paper_sound_4bit() {
        check_mult_sound(tnum_mult_cgo_paper);
    }
}
