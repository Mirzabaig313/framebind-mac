//! The four cards and the bar chart.

use framebind_core::{
    BuildCx, Dimension, ElementId, LayoutStyle, PaintRect, Role, Semantics, View,
};
use framebind_widgets::{ColorRole, SPACE, TypeRole, card, row, text, theme_source};

use crate::boxes::share;
use crate::orders::{BARS, money};
use crate::state::State;

pub(crate) fn cards(state: State) -> impl View {
    let totals = state.totals;
    row((
        number("Orders", move || totals.get().orders.to_string()),
        number("Revenue", move || money(totals.get().revenue_cents)),
        number("Customers", move || totals.get().customers.to_string()),
        number("Refunds", move || totals.get().refunds.to_string()),
    ))
    .gap(SPACE.m)
    .grow(1.0)
}

fn number(label: &'static str, value: impl Fn() -> String + 'static) -> impl View {
    let words = (
        text(label)
            .style(TypeRole::Caption)
            .color(ColorRole::OnSurfaceMuted),
        text(value).style(TypeRole::Number).name(label).max_lines(1),
    );
    share(1.0, card(words).grow(1.0))
}

/// One bar for each entry of `state.bars`, on a canvas.
pub(crate) fn chart(state: State) -> impl View {
    move |cx: &mut BuildCx| -> ElementId {
        let theme = theme_source(cx);
        let fill = LayoutStyle {
            height: Dimension::Percent(100.0),
            ..LayoutStyle::default()
        };
        let chart = cx.canvas(fill, move |painter| {
            let color = theme.get().colors.primary;
            let (width, height) = painter.size();
            let step = width / BARS as f32;
            for (bar, percent) in state.bars.get().into_iter().enumerate() {
                let bar_height = height * percent as f32 / 100.0;
                let left = bar as f32 * step + SPACE.xs / 2.0;
                let rect = PaintRect::new(left, height - bar_height, step - SPACE.xs, bar_height);
                painter.fill_rect(rect, [SPACE.xs, SPACE.xs, 0.0, 0.0], color);
            }
        });
        cx.bind_semantics(chart, || Semantics {
            role: Role::Image,
            label: Some("Orders of each hour".to_owned()),
            ..Semantics::default()
        });
        chart
    }
}
