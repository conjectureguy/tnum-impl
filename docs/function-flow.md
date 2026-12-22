# Register intersection flow

`has_common_register_value` checks whether one concrete value satisfies all four ranges and the tnum. This diagram shows how its helpers connect.

```mermaid
flowchart TD
    start["has_common_register_value(state)"] --> valid{"state.well_formed()?"}
    valid -->|No| no["false"]
    valid -->|Yes| full["merge_bounds_64()<br>Merge full-width signed and unsigned bounds"]
    valid -->|Yes| low["merge_bounds_32()<br>Merge low-32 signed and unsigned bounds"]
    full --> split["split_u64_interval_to_u32()<br>Keep high and low ranges paired"]
    split --> narrow["intersect_low_bounds()<br>Narrow low ranges; preserve high ranges"]
    low --> narrow
    narrow --> check{"Any pair passes<br>split_interval_intersects_tnum()?"}
    check -->|Yes| yes["true"]
    check -->|No pairs or none pass| no

    classDef step fill:#EEF4FF,stroke:#9DB8F2,color:#1B1F24
    classDef decision fill:#FFF6E0,stroke:#E8C36A,color:#1B1F24
    classDef success fill:#E7F6EC,stroke:#8BCB9F,color:#1B1F24
    classDef failure fill:#FDECEC,stroke:#EBA3A3,color:#1B1F24
    class full,low,split,narrow step
    class valid,check decision
    class start,yes success
    class no failure
```

`split_interval_intersects_tnum` checks both halves using `interval_intersects_tnum`. That helper uses `Tnum::is_member` and `Tnum::step` to check for an intersection without enumerating values.

`state.contains(x)` checks one supplied value against all five domains; it is useful for checking example values.

## Example

Let `B = 2^32`. The full-register range spans high portions 1 and 2, while the low bounds require values from 5 to 6. The tnum allows only high portion 1 and low values from 0 to 15.

```rust
use tnum_impl::{intersect::has_common_register_value, state::RegState, tnum::Tnum};

let b = 1u64 << 32;
let state = RegState {
    u64_bounds: (b + 3, 2 * b + 7),
    s64_bounds: (0, i64::MAX),
    u32_bounds: (5, 6),
    s32_bounds: (0, i32::MAX),
    t: Tnum { v: b, m: 15 },
};

assert!(state.contains(b + 5));
assert!(has_common_register_value(&state));

let empty = RegState { t: Tnum { v: 3 * b, m: 15 }, ..state };
assert!(!has_common_register_value(&empty));
```

The first state flows through the helpers like this:

| High range | Low range after splitting | Low range after intersection | Tnum matches? |
|---|---|---|---|
| `[1, 1]` | `[3, u32::MAX]` | `[5, 6]` | Yes |
| `[2, 2]` | `[0, 7]` | `[5, 6]` | No |

The first pair represents `B + 5` and `B + 6`, so the result is `true`. In `empty`, the tnum requires high portion 3; neither pair matches, so the result is `false`.
