use super::Tnum;

impl Tnum {
    pub fn lshift(mut self) -> Tnum {
        self.v <<= 1;
        self.m <<= 1;
        self
    }

    pub fn rshift(mut self) -> Tnum {
        self.v >>= 1;
        self.m >>= 1;
        self
    }

    pub fn add(self, q: Tnum) -> Tnum {
        assert!(
            self.is_well_formed() && q.is_well_formed(),
            "p and q are not well formed"
        );
        let min_possible_sum: u64 = self.v.wrapping_add(q.v);
        let sum_of_masks: u64 = self.m.wrapping_add(q.m);
        let max_possible_sum: u64 = min_possible_sum.wrapping_add(sum_of_masks);
        let different_carry_locations_mask: u64 = min_possible_sum ^ max_possible_sum;
        let uncertain_bits: u64 = different_carry_locations_mask | self.m | q.m;
        let sum = Tnum {
            v: min_possible_sum & (!uncertain_bits),
            m: uncertain_bits,
        };
        sum
    }

    // Quadratic in bitwidth
    pub fn mult_quadratic(self, mut q: Tnum) -> Tnum {
        assert!(
            self.is_well_formed() && q.is_well_formed(),
            "p or q is not well formed"
        );
        let mut product = Tnum { v: 0, m: 0 };
        let mut count: u32 = 0;
        while (q.v | q.m) > 0 {
            if (q.m & 1) == 1 {
                let mult_row = Tnum {
                    v: 0,
                    m: (self.v | self.m) << count,
                };
                product = product.add(mult_row);
            } else if (q.v & 1) == 1 {
                let mult_row = Tnum {
                    v: self.v << count,
                    m: self.m << count,
                };
                product = product.add(mult_row);
            }
            q = q.rshift();
            count += 1;
        }
        product
    }

    pub fn mult_cgo_paper(mut self, mut q: Tnum) -> Tnum {
        assert!(
            self.is_well_formed() && q.is_well_formed(),
            "p or q is not well formed"
        );
        let mut acc_v = Tnum {
            v: self.v.wrapping_mul(q.v),
            m: 0,
        };
        let mut acc_m = Tnum { v: 0, m: 0 };
        while (self.m | self.v) > 0 {
            if (self.m & 1) == 1 {
                // unsure bit
                let mult_row = Tnum {
                    v: 0,
                    m: (q.v | q.m),
                };
                acc_m = acc_m.add(mult_row);
            } else if (self.v & 1) == 1 {
                let mult_row = Tnum { v: 0, m: q.m };
                acc_m = acc_m.add(mult_row);
            }
            self = self.rshift();
            q = q.lshift();
        }
        acc_v = acc_v.add(acc_m);
        acc_v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            p.add(q),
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
            p.mult_quadratic(q),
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
            p.mult_cgo_paper(q),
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
                vec.push(Tnum { v: v, m: m });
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
                for x in (0..(1u64 << bits)).filter(|&x| p.is_member(x)) {
                    for y in (0..(1u64 << bits)).filter(|&y| q.is_member(y)) {
                        let z = x.wrapping_mul(y);
                        assert!(
                            r.is_member(z),
                            "unsound: {:?} * {:?} = {:?}, but {} * {} = {} is not a member",
                            p,
                            q,
                            r,
                            x,
                            y,
                            z
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn mult_quadratic_sound_4bit() {
        check_mult_sound(Tnum::mult_quadratic);
    }

    #[test]
    fn mult_cgo_paper_sound_4bit() {
        check_mult_sound(Tnum::mult_cgo_paper);
    }
}
