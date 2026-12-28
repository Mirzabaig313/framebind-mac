//! The orders, in a list that builds only the rows near the window or with every row built.

use framebind_core::{Align, BuildCx, ElementId, View};
use framebind_widgets::{
    ColorRole, SPACE, Text, TypeRole, column, row, scroll_view, text, virtual_list,
};

use crate::Table;
use crate::boxes::{fixed_height, share};
use crate::orders::money;
use crate::state::State;

const ROW_HEIGHT: f32 = 32.0;

pub(crate) fn table(state: State, table: Table) -> impl View {
    let rows: Box<dyn View> = match table {
        Table::Virtual => Box::new(rows_in_view(state)),
        Table::All => Box::new(all_rows(state)),
    };
    column((header(), rows)).grow(1.0)
}

fn header() -> impl View {
    let titles = ["Order", "Customer", "City", "Status", "Amount"];
    let titles = titles.map(|title| {
        text(title)
            .style(TypeRole::Caption)
            .color(ColorRole::OnSurfaceMuted)
    });
    order_cells(titles)
}

fn rows_in_view(state: State) -> impl View {
    let shown = state.shown;
    virtual_list(
        move || shown.with(Vec::len),
        ROW_HEIGHT,
        move |index| order_row(state, shown.with(|shown| shown[index])),
    )
    .key(move |index| shown.with(|shown| shown.get(index).copied()))
    .offset(state.offset)
}

fn all_rows(state: State) -> impl View {
    let rows = move |cx: &mut BuildCx| -> ElementId {
        let rows = cx.element();
        let places = move || state.shown.get();
        cx.bind_keyed_children(rows, places, move |cx, &place| {
            order_row(state, place).build(cx)
        });
        rows
    };
    scroll_view((rows,)).offset(state.offset)
}

/// The row of the order at `place` in `state.orders`.
fn order_row(state: State, place: usize) -> impl View {
    state.orders.with(|orders| {
        let order = &orders[place];
        order_cells([
            text(format!("#{}", order.id)),
            text(order.customer.clone()),
            text(order.city),
            text(order.status),
            text(money(order.cents)),
        ])
    })
}

fn order_cells(cells: [Text; 5]) -> impl View {
    let [id, customer, city, status, amount] = cells.map(|cell| cell.max_lines(1));
    let cells = row((
        share(1.0, id),
        share(2.0, customer),
        share(1.0, city),
        share(1.0, status),
        share(1.0, amount),
    ));
    let cells = cells
        .align(Align::Center)
        .padding_xy(SPACE.s, 0.0)
        .grow(1.0);
    fixed_height(ROW_HEIGHT, cells)
}
