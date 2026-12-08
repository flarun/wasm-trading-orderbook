use crate::book::{OrderBook, Side};
use crate::symbol::Symbol;
use crate::ui::{ACCENT_GOLD, ASK_TEXT, BID_TEXT};
use egui::{Color32, RichText, Ui};

pub fn render_simulator(
    ui: &mut Ui,
    symbol: Symbol,
    book: &OrderBook,
    mid_price: f64,
    side: &mut Side,
    order_qty: &mut f64,
    fee_bps: &mut f64,
) {
    ui.strong("ILLUSTRATIVE MARKET-ORDER SIMULATOR");
    ui.label(
        RichText::new(
            "Estimates a sweep of the currently displayed book; it does not place orders.",
        )
        .small()
        .color(ACCENT_GOLD),
    );

    ui.horizontal_wrapped(|ui| {
        if ui
            .selectable_label(*side == Side::Buy, RichText::new("BUY").color(BID_TEXT))
            .clicked()
        {
            *side = Side::Buy;
        }
        if ui
            .selectable_label(*side == Side::Sell, RichText::new("SELL").color(ASK_TEXT))
            .clicked()
        {
            *side = Side::Sell;
        }
        ui.add(
            egui::DragValue::new(order_qty)
                .speed((symbol.default_sim_qty() * 0.01).max(0.0001))
                .prefix("Qty: ")
                .suffix(format!(" {}", symbol.base_asset())),
        );
        ui.add(
            egui::DragValue::new(fee_bps)
                .speed(0.1)
                .prefix("Fee: ")
                .suffix(" bps"),
        );
    });

    if !order_qty.is_finite() || *order_qty <= 0.0 {
        ui.colored_label(ASK_TEXT, "Enter a finite quantity greater than zero.");
        return;
    }
    if !fee_bps.is_finite() || *fee_bps < 0.0 {
        ui.colored_label(ASK_TEXT, "Fee must be a finite, non-negative number.");
        return;
    }
    if !mid_price.is_finite() || mid_price <= 0.0 {
        ui.colored_label(Color32::GRAY, "Waiting for a valid order book.");
        return;
    }

    let fill = book.simulate_market_order(*side, *order_qty);
    if fill.filled_qty <= 0.0 {
        ui.colored_label(Color32::GRAY, "No liquidity available on this side.");
        return;
    }

    let fill_color = if fill.fully_filled {
        BID_TEXT
    } else {
        ACCENT_GOLD
    };
    ui.horizontal_wrapped(|ui| {
        ui.colored_label(
            fill_color,
            if fill.fully_filled {
                "FULL FILL"
            } else {
                "PARTIAL FILL"
            },
        );
        ui.separator();
        ui.label(format!(
            "Filled {} / {} {}",
            symbol.format_qty(fill.filled_qty),
            symbol.format_qty(fill.requested_qty),
            symbol.base_asset()
        ));
        ui.separator();
        ui.label(format!("VWAP ${}", symbol.format_price(fill.vwap)));
        ui.separator();
        ui.label(format!("Worst ${}", symbol.format_price(fill.worst_price)));
        ui.separator();
        ui.label(format!("{} levels", fill.levels_used));
    });

    ui.horizontal_wrapped(|ui| {
        ui.label(format!(
            "Slippage vs mid: {:+.2} bps",
            fill.slippage_vs_mid_bps(mid_price)
        ));
        ui.separator();
        ui.label(format!(
            "Impact vs touch: {:+.2} bps",
            fill.impact_vs_touch_bps()
        ));
        ui.separator();
        ui.label(format!("Notional: ${:.2}", fill.notional));
        ui.separator();
        ui.label(format!("Fee: ${:.2}", fill.fee(*fee_bps)));
        ui.separator();
        ui.label(format!("Net USDT: ${:.2}", fill.net_usdt(*fee_bps)));
    });
}
