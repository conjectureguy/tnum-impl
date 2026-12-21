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

#[cfg(test)]
mod tests {
    use super::{merge_bounds_32, merge_bounds_64};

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
