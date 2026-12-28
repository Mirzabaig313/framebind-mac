# Values to test against

Worked out from SPEC.md with a Python script that shares no code with any of the apps.

## Rows

| i | h | id | customer | city | status | cents | shown |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 2654435761 | #100000 | Ben Lopez | Porto | Refunded | 41003 | $410.03 |
| 1 | 1013904226 | #100001 | Cleo Grant | Malmo | Refunded | 15970 | $159.70 |
| 2 | 3668339987 | #100002 | Dan Berg | Porto | Sent | 6474 | $64.74 |
| 999 | 145972072 | #100999 | Ines Grant | Malmo | Open | 2727 | $27.27 |
| 99999 | 1712305312 | #199999 | Ada Klein | Berlin | Refunded | 26627 | $266.27 |
| 999999 | 4238151232 | #1099999 | Ada Evans | Quito | Paid | 15169 | $151.69 |

## Bars

Percent of the height, bar 0 first:

`21, 86, 87, 72, 57, 58, 43, 44, 29, 94, 95, 80, 65, 66, 51, 52, 37, 22, 23, 88, 89, 74, 59, 60`

## Search `ada` and sort by amount

The amount sort is ascending here, and equal amounts keep the order of their ids. SPEC.md names no direction.

| Rows | Found by `ada` | First three found (i) | Lowest three amounts (i) | Highest amount (cents) |
| --- | --- | --- | --- | --- |
| 1,000 | 62 | 15, 31, 47 | 984, 609, 607 | 50487 |
| 100,000 | 6,250 | 15, 31, 47 | 8736, 59285, 10945 | 50498 |

## Where SPEC.md leaves room

What the Framebind app does there, so that the other versions can do the same:

- **Between `first-frame` and `begin`** it rests for 1 s.
- **Steps:** step `k`, counted from 0, comes at `begin` + `k` times the step's length, and `end` at `begin` + the number of steps times the length. So `sort` and `search` take 5 s, and `rest`, `scroll` and `live` 10 s. A late frame does the step that is due by then.
- **`scroll`:** 625 steps. The table stands at `24 * min(k + 1, 624 - k)` points, at most 7,488.
- **`sort`:** ascending, step 0 sorts by amount, step 1 by id, and so on. **`search`:** step 0 sets `ada`, step 1 clears it.
- **`live`:** step `k` adds 1 to Orders, Customers and Refunds and $19.99 to Revenue, and turns bar `k mod 24` from `p` to `20 + (p + 17) mod 80`.
- **The cards at the start:** the number of rows, the sum of the amounts, the smaller of 256 and the number of rows, and the number of rows with the status Refunded.
- **The rows** are made at the start and kept in memory, as an app's orders would be.
