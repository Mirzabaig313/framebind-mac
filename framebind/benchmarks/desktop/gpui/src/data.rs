//! The dashboard's data, worked out from the row's number alone (SPEC.md, "The data").

use gpui::SharedString;

const FIRST: [&str; 16] = [
    "Ada", "Ben", "Cleo", "Dan", "Eva", "Finn", "Gita", "Hugo", "Ines", "Jon", "Kira", "Leo",
    "Mona", "Nils", "Olga", "Paul",
];
const LAST: [&str; 16] = [
    "Adler", "Berg", "Costa", "Dahl", "Evans", "Fuchs", "Grant", "Holm", "Ito", "Jansen", "Klein",
    "Lopez", "Meyer", "Novak", "Okoye", "Price",
];
const CITY: [&str; 12] = [
    "Berlin", "Porto", "Oslo", "Lima", "Kyoto", "Cairo", "Quito", "Turin", "Ghent", "Perth",
    "Accra", "Malmo",
];
const STATUS: [&str; 4] = ["Paid", "Open", "Sent", "Refunded"];
pub const BARS: usize = 24;

pub struct Order {
    pub id: SharedString,
    pub customer: SharedString,
    pub city: &'static str,
    pub status: &'static str,
    pub cents: u64,
}

fn hash(i: u64) -> u64 {
    i.wrapping_add(1).wrapping_mul(2_654_435_761) % (1 << 32)
}

impl Order {
    pub fn new(i: usize) -> Self {
        let h = hash(i as u64);
        let pick = |divisor: u64, len: usize| (h / divisor) as usize % len;
        Self {
            id: format!("#{}", 100_000 + i).into(),
            customer: format!("{} {}", FIRST[pick(1, 16)], LAST[pick(16, 16)]).into(),
            city: CITY[pick(256, 12)],
            status: STATUS[pick(4_096, 4)],
            cents: 500 + (h / 65_536) % 50_000,
        }
    }

    fn matches(&self, query: &str) -> bool {
        contains_ignoring_case(&self.customer, query) || contains_ignoring_case(self.city, query)
    }
}

fn contains_ignoring_case(text: &str, query: &str) -> bool {
    query.is_empty()
        || text
            .as_bytes()
            .windows(query.len())
            .any(|part| part.eq_ignore_ascii_case(query.as_bytes()))
}

pub fn orders(count: usize) -> Vec<Order> {
    (0..count).map(Order::new).collect()
}

/// The height of each bar, in percent.
pub fn bars() -> [u64; BARS] {
    std::array::from_fn(|b| 20 + hash(b as u64) % 80)
}

fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

pub fn dollars(cents: u64) -> String {
    format!("${}.{:02}", thousands(cents / 100), cents % 100)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sort {
    Id,
    Amount,
}

impl Sort {
    pub fn toggled(self) -> Self {
        match self {
            Self::Id => Self::Amount,
            Self::Amount => Self::Id,
        }
    }
}

/// Which orders the table shows, in order: their places in `orders`.
pub fn visible(orders: &[Order], query: &str, sort: Sort) -> Vec<usize> {
    let mut shown: Vec<usize> = (0..orders.len()).filter(|&i| orders[i].matches(query)).collect();
    if sort == Sort::Amount {
        shown.sort_by_key(|&i| orders[i].cents);
    }
    shown
}

/// The numbers on the four cards.
pub struct Figures {
    orders: u64,
    revenue_cents: u64,
    customers: u64,
    refunds: u64,
}

impl Figures {
    pub fn of(orders: &[Order]) -> Self {
        let names: std::collections::HashSet<&str> = orders.iter().map(|o| &*o.customer).collect();
        Self {
            orders: orders.len() as u64,
            revenue_cents: orders.iter().map(|o| o.cents).sum(),
            customers: names.len() as u64,
            refunds: orders.iter().filter(|o| o.status == "Refunded").count() as u64,
        }
    }

    /// One tick of the live scenario: every number changes.
    pub fn tick(&mut self) {
        self.orders += 1;
        self.revenue_cents += 1_999;
        self.customers += 1;
        self.refunds += 1;
    }

    pub fn cards(&self) -> [(&'static str, String); 4] {
        [
            ("Orders", thousands(self.orders)),
            ("Revenue", dollars(self.revenue_cents)),
            ("Customers", thousands(self.customers)),
            ("Refunds", thousands(self.refunds)),
        ]
    }
}

/// One tick of the live scenario: bar `step mod 24` changes and stays within 20 to 99 percent.
pub fn tick_bar(bars: &mut [u64; BARS], step: u32) {
    let bar = &mut bars[step as usize % BARS];
    *bar = 20 + (*bar + 17) % 80;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_match_the_vectors() {
        let expected = [
            (0, 2_654_435_761, "#100000", "Ben Lopez", "Porto", "Refunded", 41_003, "$410.03"),
            (1, 1_013_904_226, "#100001", "Cleo Grant", "Malmo", "Refunded", 15_970, "$159.70"),
            (2, 3_668_339_987, "#100002", "Dan Berg", "Porto", "Sent", 6_474, "$64.74"),
            (999, 145_972_072, "#100999", "Ines Grant", "Malmo", "Open", 2_727, "$27.27"),
            (99_999, 1_712_305_312, "#199999", "Ada Klein", "Berlin", "Refunded", 26_627, "$266.27"),
            (999_999, 4_238_151_232, "#1099999", "Ada Evans", "Quito", "Paid", 15_169, "$151.69"),
        ];
        for (i, h, id, customer, city, status, cents, shown) in expected {
            let order = Order::new(i);
            assert_eq!(hash(i as u64), h);
            assert_eq!((&*order.id, &*order.customer), (id, customer));
            assert_eq!((order.city, order.status, order.cents), (city, status, cents));
            assert_eq!(dollars(order.cents), shown);
        }
    }

    #[test]
    fn bars_match_the_vectors() {
        let expected = [
            21, 86, 87, 72, 57, 58, 43, 44, 29, 94, 95, 80, 65, 66, 51, 52, 37, 22, 23, 88, 89, 74,
            59, 60,
        ];
        assert_eq!(bars(), expected);
    }

    #[test]
    fn search_and_sort_match_the_vectors() {
        for (rows, found, lowest, highest) in
            [(1_000, 62, [984, 609, 607], 50_487), (100_000, 6_250, [8_736, 59_285, 10_945], 50_498)]
        {
            let orders = orders(rows);
            for query in ["ada", "ADA"] {
                let shown = visible(&orders, query, Sort::Id);
                assert_eq!((shown.len(), &shown[..3]), (found, &[15, 31, 47][..]));
            }
            let sorted = visible(&orders, "", Sort::Amount);
            assert_eq!(sorted.len(), rows);
            assert_eq!(sorted[..3], lowest);
            assert_eq!(orders[sorted[rows - 1]].cents, highest);
        }
    }

    #[test]
    fn search_finds_cities_and_can_find_nothing() {
        let orders = orders(1_000);
        let shown = visible(&orders, "PORTO", Sort::Id);
        assert!(!shown.is_empty() && shown.iter().all(|&i| orders[i].city == "Porto"));
        assert!(visible(&orders, "a query longer than any name or city", Sort::Id).is_empty());
    }

    #[test]
    fn large_numbers_get_commas() {
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1_000_000), "1,000,000");
        assert_eq!(dollars(123_456_789), "$1,234,567.89");
    }

    #[test]
    fn a_live_tick_changes_every_number_and_one_bar() {
        let mut figures = Figures::of(&orders(1_000));
        let before = figures.cards();
        figures.tick();
        assert!(before.iter().zip(figures.cards()).all(|(old, new)| old.1 != new.1));

        let mut now = bars();
        for step in 0..100 {
            let old = now;
            tick_bar(&mut now, step);
            assert_eq!(old.iter().zip(&now).filter(|(a, b)| a != b).count(), 1);
            assert!(now.iter().all(|bar| (20..100).contains(bar)));
        }
    }
}
