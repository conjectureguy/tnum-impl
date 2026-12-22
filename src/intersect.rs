use crate::tnum::Tnum;
use crate::interval::interval_intersects_tnum;
use crate::state::RegState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SplitRegisterInterval {
    low: (u32, u32),
    high: (u32, u32)
}

fn merge_bounds_64(
    unsigned_interval: (u64, u64),
    signed_interval: (i64, i64)
) -> Vec<(u64, u64)> {
    let (umin, umax) = unsigned_interval;
    let (smin, smax) = signed_interval;

    assert!(umin <= umax && smin <= smax);
    
    let mut intervals = Vec::with_capacity(2);

    let mut add_intersection = |lb: u64, ub: u64| {
        let lower = lb.max(umin);
        let upper = ub.min(umax);

        if lower <= upper {
            intervals.push((lower, upper));
        }
    };

    if smin < 0 && smax >= 0 {
        // now we split the interval into 2
        // [0, smax] U [smin as u64, u64::MAX]
        add_intersection(0, smax as u64);
        add_intersection(smin as u64, u64::MAX);
    }
    else {
        // only 1 interval is enough
        // and it is monotonic too since -1 is u64::MAX
        add_intersection(smin as u64, smax as u64);
    }

    intervals
}

fn merge_bounds_32(
    unsigned_interval: (u32, u32),
    signed_interval: (i32, i32)
) -> Vec<(u32, u32)> {
    let (umin, umax) = unsigned_interval;
    let (smin, smax) = signed_interval;

    assert!(umin <= umax && smin <= smax);
    
    let mut intervals = Vec::with_capacity(2);

    let mut add_intersection = |lb: u32, ub: u32| {
        let lower = lb.max(umin);
        let upper = ub.min(umax);

        if lower <= upper {
            intervals.push((lower, upper));
        }
    };

    if smin < 0 && smax >= 0 {
        // now we split the interval into 2
        // [0, smax] U [smin as u32, u32::MAX]
        add_intersection(0, smax as u32);
        add_intersection(smin as u32, u32::MAX);
    }
    else {
        // only 1 interval is enough
        // and it is monotonic too since -1 is u32::MAX
        add_intersection(smin as u32, smax as u32);
    }

    intervals
}

fn split_u64_interval_to_u32(interval: (u64, u64)) -> Vec<SplitRegisterInterval> {
    let (lb_u64, ub_u64) = interval;
    assert!(lb_u64 <= ub_u64);

    let lb_high = (lb_u64 >> 32) as u32;
    let lb_low = lb_u64 as u32;
    let ub_high = (ub_u64 >> 32) as u32;
    let ub_low = ub_u64 as u32;

    let mut split_intervals = Vec::with_capacity(3);

    if lb_high == ub_high {
        split_intervals.push(SplitRegisterInterval {
            low: (lb_low, ub_low),
            high: (lb_high, ub_high)
        });
    }
    else {
        // can have 2 or 3 intervals
        split_intervals.push(SplitRegisterInterval {
            low: (lb_low, u32::MAX),
            high: (lb_high, lb_high)
        });
        split_intervals.push(SplitRegisterInterval {
            low: (0, ub_low),
            high: (ub_high, ub_high)
        });
        if lb_high + 1 < ub_high {
            split_intervals.push(SplitRegisterInterval {
                low: (0, u32::MAX),
                high: (lb_high + 1, ub_high - 1)
            });
        }
    }
    
    split_intervals
}

fn intersect_low_bounds(
    split_intervals: &[SplitRegisterInterval],
    low_intervals: &[(u32, u32)]
) -> Vec<SplitRegisterInterval> {
    // in split_intervals, we don't worry about the upper 32 bits
    let mut res_vec: Vec<SplitRegisterInterval> = Vec::new();
    for split_interval in split_intervals {
        for low_interval in low_intervals {
            let lb = split_interval.low.0.max(low_interval.0);
            let ub = split_interval.low.1.min(low_interval.1);
            if lb > ub {
                continue;
            }
            res_vec.push(SplitRegisterInterval{
                low: (lb, ub),
                high: split_interval.high
            });
        }
    }

    res_vec
}

fn split_interval_intersects_tnum(
    split_interval: SplitRegisterInterval,
    t: Tnum
) -> bool {
    let t_high = Tnum {
        v: t.v >> 32,
        m: t.m >> 32
    };
    let t_low = Tnum {
        v: t.v & 0xFFFF_FFFF,
        m: t.m & 0xFFFF_FFFF,
    };

    interval_intersects_tnum(split_interval.low.0.into(), split_interval.low.1.into(), t_low)
    && interval_intersects_tnum(split_interval.high.0.into(), split_interval.high.1.into(), t_high)
}

pub fn has_common_register_value(state: &RegState) -> bool {
    if !state.well_formed() {
        return false;
    }

    let intervals_u64 = merge_bounds_64(state.u64_bounds, state.s64_bounds);
    let intervals_u32 = merge_bounds_32(state.u32_bounds, state.s32_bounds);

    let mut split_intervals: Vec<SplitRegisterInterval> = Vec::new();
    for interval in intervals_u64 {
        split_intervals.extend(split_u64_interval_to_u32(interval).iter());    
    }

    // this intersects the u32 interval and the u64 intervals
    let intersected_interval = intersect_low_bounds(&split_intervals, &intervals_u32);

    // the union of intersected_interval is my range
    // now we need to check if atleast one of them lies in my tnum

    for split_interval in intersected_interval {
        if split_interval_intersects_tnum(split_interval, state.t) {
            return true;
        }
    }

    false
}


// TESTS
#[cfg(test)]
mod tests {
    use super::{intersect_low_bounds, merge_bounds_32, merge_bounds_64, split_interval_intersects_tnum, split_u64_interval_to_u32, SplitRegisterInterval};
    use super::has_common_register_value;
    use crate::state::RegState;
    use crate::tnum::Tnum;

    #[test]
    fn has_common_register_value_examples() {
        let state = RegState {
            u64_bounds: (5, 5),
            s64_bounds: (5, 5),
            u32_bounds: (5, 5),
            s32_bounds: (5, 5),
            t: Tnum { v: 5, m: 0 },
        };

        assert!(has_common_register_value(&state));
        assert!(!has_common_register_value(&RegState {
            u32_bounds: (6, 6),
            ..state
        }));
        assert!(!has_common_register_value(&RegState {
            t: Tnum { v: 6, m: 0 },
            ..state
        }));
    }

    #[test]
    fn has_common_register_value_rejects_invalid_bounds() {
        let state = RegState {
            u64_bounds: (6, 5),
            s64_bounds: (5, 5),
            u32_bounds: (5, 5),
            s32_bounds: (5, 5),
            t: Tnum { v: 5, m: 0 },
        };

        assert!(!has_common_register_value(&state));
    }

    #[test]
    fn split_interval_intersects_tnum_examples() {
        let t = Tnum { v: 1u64 << 32, m: 15 };

        assert!(split_interval_intersects_tnum(
            SplitRegisterInterval { low: (5, 10), high: (1, 1) },
            t,
        ));
        assert!(!split_interval_intersects_tnum(
            SplitRegisterInterval { low: (5, 10), high: (2, 2) },
            t,
        ));
        assert!(!split_interval_intersects_tnum(
            SplitRegisterInterval { low: (20, 30), high: (1, 1) },
            t,
        ));
    }

    #[test]
    fn intersect_low_bounds_examples() {
        let split = SplitRegisterInterval { low: (5, 15), high: (1, 3) };

        assert_eq!(
            intersect_low_bounds(&[split], &[(10, 20)]),
            vec![SplitRegisterInterval { low: (10, 15), high: (1, 3) }],
        );
        assert!(intersect_low_bounds(&[split], &[(20, 30)]).is_empty());
        assert_eq!(
            intersect_low_bounds(&[split], &[(15, 20)]),
            vec![SplitRegisterInterval { low: (15, 15), high: (1, 3) }],
        );
        assert_eq!(
            intersect_low_bounds(
                &[split, SplitRegisterInterval { low: (0, 7), high: (4, 4) }],
                &[(5, 6), (10, 12)],
            ),
            vec![
                SplitRegisterInterval { low: (5, 6), high: (1, 3) },
                SplitRegisterInterval { low: (10, 12), high: (1, 3) },
                SplitRegisterInterval { low: (5, 6), high: (4, 4) },
            ],
        );
    }

    #[test]
    fn split_u64_interval_examples() {
        let b = 1u64 << 32;

        assert_eq!(
            split_u64_interval_to_u32((b + 3, b + 7)),
            vec![SplitRegisterInterval { low: (3, 7), high: (1, 1) }],
        );
        assert_eq!(
            split_u64_interval_to_u32((b + 3, 2 * b + 7)),
            vec![
                SplitRegisterInterval { low: (3, u32::MAX), high: (1, 1) },
                SplitRegisterInterval { low: (0, 7), high: (2, 2) },
            ],
        );
        assert_eq!(
            split_u64_interval_to_u32((b + 3, 3 * b + 7)),
            vec![
                SplitRegisterInterval { low: (3, u32::MAX), high: (1, 1) },
                SplitRegisterInterval { low: (0, 7), high: (3, 3) },
                SplitRegisterInterval { low: (0, u32::MAX), high: (2, 2) },
            ],
        );
    }

    #[test]
    fn merge_bounds_64_examples() {
        assert_eq!(merge_bounds_64((5, 15), (10, 20)), vec![(10, 15)]);
        assert!(merge_bounds_64((10, 20), (0, 5)).is_empty());
        assert_eq!(
            merge_bounds_64((0, u64::MAX), (-3, -1)),
            vec![(u64::MAX - 2, u64::MAX)],
        );
        assert_eq!(
            merge_bounds_64((0, u64::MAX), (-3, 5)),
            vec![(0, 5), (u64::MAX - 2, u64::MAX)],
        );
    }

    #[test]
    fn merge_bounds_32_examples() {
        assert_eq!(merge_bounds_32((5, 15), (10, 20)), vec![(10, 15)]);
        assert!(merge_bounds_32((10, 20), (0, 5)).is_empty());
        assert_eq!(
            merge_bounds_32((0, u32::MAX), (-3, -1)),
            vec![(u32::MAX - 2, u32::MAX)],
        );
        assert_eq!(
            merge_bounds_32((0, u32::MAX), (-3, 5)),
            vec![(0, 5), (u32::MAX - 2, u32::MAX)],
        );
    }
}
