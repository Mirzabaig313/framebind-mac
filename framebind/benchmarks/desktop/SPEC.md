# The dashboard: one app, five frameworks

The same small desktop app in Framebind, GPUI, Rune, AwAUI and One, to compare what each needs for the same work. Every version follows this page. Each is written the way its framework's own documentation teaches, with its own widgets, its defaults for drawing and scrolling, and a release build.

## The window

1200 x 800 points, title `Dashboard`, light theme, the system's font at 13 points for rows. From left to right and top to bottom:

- **Sidebar**, 200 wide: the words Overview, Orders and Messages. Overview is chosen.
- **Top bar**, 48 high: a search field (`Search orders`) and a button `Sort by amount`.
- **Four cards** in a row, 88 high: a label and a number (Orders, Revenue, Customers, Refunds).
- **A bar chart**, 160 high: 24 bars, drawn with the framework's own drawing or as 24 boxes.
- **The orders table**, the rest: a header and rows 32 high with five columns: id, customer, city, status, amount.

## The data

Row `i`, counted from 0, in 64-bit unsigned arithmetic that wraps: `h = (i + 1) * 2654435761 mod 2^32`.

- id: `#` and `100000 + i`
- customer: `FIRST[h mod 16]`, a space, `LAST[(h / 16) mod 16]` (whole division)
- city: `CITY[(h / 256) mod 12]`
- status: `STATUS[(h / 4096) mod 4]`
- amount in cents: `500 + (h / 65536) mod 50000`, shown as `$` and two decimals

FIRST: Ada, Ben, Cleo, Dan, Eva, Finn, Gita, Hugo, Ines, Jon, Kira, Leo, Mona, Nils, Olga, Paul
LAST: Adler, Berg, Costa, Dahl, Evans, Fuchs, Grant, Holm, Ito, Jansen, Klein, Lopez, Meyer, Novak, Okoye, Price
CITY: Berlin, Porto, Oslo, Lima, Kyoto, Cairo, Quito, Turin, Ghent, Perth, Accra, Malmo
STATUS: Paid, Open, Sent, Refunded

Bar `b` of the chart is `20 + ((b + 1) * 2654435761 mod 2^32) mod 80` percent of the height.

## Start

`dashboard --rows <n> --run <scenario>`. `--table all` makes every row a real element, `--table virtual` (the default) uses the framework's list for many rows.

The app writes one line to standard output for each mark, with nothing buffered: `first-frame` once the first frame with content was handed to the system, `begin` and `end` around the scenario's work. It exits by itself with code 0 one second after `end`.

## Scenarios

The app does the steps itself on a timer, as if a person had, through the same state its widgets write, so that no tool has to send input.

| `--run` | What happens between `begin` and `end` |
| --- | --- |
| `rest` | Nothing, for 10 s |
| `scroll` | The table moves by 24 points every 16 ms, down for 5 s and up for 5 s |
| `sort` | 20 times, 250 ms apart: the sort switches between amount and id |
| `search` | 20 times, 250 ms apart: the search text switches between `ada` and empty; rows whose customer or city holds it, in capitals or not, stay |
| `live` | 10 s: every 100 ms the four numbers and one bar change |

With 1,000 and 100,000 rows, virtual; with 1,000 rows also `--table all`. The 1,000,000-row list runs `rest` and `scroll`.

## What is measured

A runner outside the apps starts each one, reads the marks and asks the system: processor time of the app's processes between `begin` and `end`, memory (physical footprint) at `end` and its peak, the time from the start of the process to `first-frame`, and the size of the finished app. Every number is a median of five runs, the apps take turns, and all of them run on one machine in one session. No app reports a number about itself.
