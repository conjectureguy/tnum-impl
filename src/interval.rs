use crate::tnum::Tnum;

pub fn interval_intersects_tnum(l: u64, r: u64, t: Tnum) -> bool {
    if l > r || l > (t.v | t.m) {
        return false;
    }
    if t.is_member(l) {
        return true;
    }
    t.step(l) <= r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_intersects_tnum_brute_force_4bit() {
        for v in 0u64..16 {
            for m in (0u64..16).filter(|&m| v & m == 0) {
                let t = Tnum { v, m };
                for l in 0u64..=20 {
                    for r in 0u64..=20 {
                        let expected = (l..=r).any(|x| t.is_member(x));
                        assert_eq!(
                            interval_intersects_tnum(l, r, t),
                            expected,
                            "t={t:?}, interval=[{l}, {r}]",
                        );
                    }
                }
            }
        }
    }
}
