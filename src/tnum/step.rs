use super::Tnum;

pub fn tnum_step(t: Tnum, z: u64) -> u64 {
    let t_min: u64 = t.v;
    let t_max: u64 = t.v | t.m;
    if z >= t_max {
        return t_max;
    }
    if z < t_min {
        return t_min;
    }
    let j: u64 = t.v | (t.m & z);
    // j has the same bits as z in the unknown trit locs
    // so the only place j and z can differ is one of the fixed bits of tnum
    if j > z {
        // the first different bit is 1 in j and 0 in z
        let p: u64 = (!z) & t.v & (!t.m);
        let msb = 64 - p.leading_zeros(); // one based msb for the first different bit
        let q: u64 = u64::MAX << msb;
        let res: u64 = (q & z) | ((!q) & t.v);
        return res;
    } else {
        // the first different bit is 0 in j and 1 in z
        let p: u64 = z & (!t.v) & (!t.m);
        let msb = 64 - p.leading_zeros();
        let q: u64 = u64::MAX << msb;
        let w: u64 = (q & t.m & z) | (q & (!t.m));
        let u: u64 = w + (1u64 << msb);

        let res: u64 = (u & t.m) | t.v;
        return res;
    }
}

#[cfg(test)]
mod tests {
    use super::tnum_step;
    use crate::tnum::{Tnum, is_member};

    #[test]
    fn step_brute_force_8bit() {
        for v in 0u64..256 {
            for m in (0u64..256).filter(|&m| v & m == 0) {
                let t = Tnum { v, m };
                let t_max = v | m;
                for z in 0u64..300 {
                    let expected = ((z + 1)..=t_max)
                        .find(|&x| is_member(x, t))
                        .unwrap_or(t_max);
                    assert_eq!(tnum_step(t, z), expected, "t={t:?}, z={z}");
                }
            }
        }
    }
}
