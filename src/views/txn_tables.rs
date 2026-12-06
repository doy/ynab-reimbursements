use cursive::view::{Nameable, View};

const SELECTED_TOTAL_ID: &str = "selected_total";
const INFLOWS_TOTAL_ID: &str = "inflows_total";
const OUTFLOWS_TOTAL_ID: &str = "outflows_total";
const INFLOWS_TABLE_ID: &str = "inflows_table";
const OUTFLOWS_TABLE_ID: &str = "outflows_table";

pub struct TxnTables {
    view: super::util::FullView<cursive::views::LinearLayout>,
}

impl cursive::view::ViewWrapper for TxnTables {
    cursive::wrap_impl!(
        self.view: super::util::FullView<cursive::views::LinearLayout>
    );
}

impl TxnTables {
    pub fn new(id: &'static str, plan: &crate::ynab::Plan) -> Self {
        let term_width = crossterm::terminal::size().unwrap().0;

        let mut layout = cursive::views::LinearLayout::vertical();

        let mut header = cursive::views::LinearLayout::horizontal();
        header.add_child(cursive::views::TextView::new(format!(
            "Plan: {}",
            plan.name(),
        )));
        header.add_child(cursive::views::ResizedView::with_full_width(
            cursive::views::TextView::new("Selected: $0.00 (0 transactions)")
                .h_align(cursive::align::HAlign::Right)
                .with_name(SELECTED_TOTAL_ID),
        ));
        layout.add_child(header);
        layout.add_child(cursive::views::TextView::new(
            "=".repeat(term_width.into()).to_string(),
        ));

        let inflows = plan
            .reimbursables()
            .iter()
            .filter(|t| !t.reimbursed && t.amount > 0)
            .cloned()
            .collect();
        let mut inflows_table =
            super::txn_table::TxnTable::new(inflows, INFLOWS_TABLE_ID);
        layout.add_child(
            cursive::views::TextView::new(format!(
                "Inflows: {} ({} transaction{}",
                crate::ynab::format_amount(inflows_table.amount()),
                inflows_table.len(),
                if inflows_table.len() == 1 { ") " } else { "s)" }
            ))
            .with_name(INFLOWS_TOTAL_ID),
        );
        layout.add_child(
            cursive::views::CircularFocus::new(
                cursive::views::ResizedView::with_min_height(
                    inflows_table.len().clamp(1, 5) + 2,
                    cursive::views::ResizedView::with_full_width(
                        inflows_table,
                    ),
                ),
            )
            .wrap_arrows(),
        );

        layout.add_child(cursive::views::TextView::new(
            "=".repeat(term_width.into()).to_string(),
        ));

        let outflows = plan
            .reimbursables()
            .iter()
            .filter(|t| !t.reimbursed && t.amount <= 0)
            .cloned()
            .collect();
        let mut outflows_table =
            super::txn_table::TxnTable::new(outflows, OUTFLOWS_TABLE_ID);
        layout.add_child(
            cursive::views::TextView::new(format!(
                "Outflows: {} ({} transaction{}",
                crate::ynab::format_amount(outflows_table.amount()),
                outflows_table.len(),
                if outflows_table.len() == 1 {
                    ") "
                } else {
                    "s)"
                }
            ))
            .with_name(OUTFLOWS_TOTAL_ID),
        );
        layout.add_child(
            cursive::views::CircularFocus::new(
                cursive::views::ResizedView::with_full_screen(outflows_table),
            )
            .wrap_arrows(),
        );

        let event_view = cursive::views::OnEventView::new(layout)
            .on_event(cursive::event::Key::F0, move |s| {
                submit(s);
            })
            .on_event('r', move |s| {
                refresh(s);
            })
            .on_pre_event_inner(' ', |v, _| Some(select(v)))
            .with_name(id);

        TxnTables { view: event_view }
    }
}

fn submit(s: &mut cursive::Cursive) {
    let inflows: Vec<_> = s
        .call_on_name(
            INFLOWS_TABLE_ID,
            |v: &mut cursive::views::OnEventView<
                super::txn_table::TxnTableView,
            >| {
                v.get_inner_mut()
                    .borrow_items()
                    .iter()
                    .filter(|t| t.selected)
                    .cloned()
                    .collect()
            },
        )
        .unwrap();
    let outflows: Vec<_> = s
        .call_on_name(
            OUTFLOWS_TABLE_ID,
            |v: &mut cursive::views::OnEventView<
                super::txn_table::TxnTableView,
            >| {
                v.get_inner_mut()
                    .borrow_items()
                    .iter()
                    .filter(|t| t.selected)
                    .cloned()
                    .collect()
            },
        )
        .unwrap();
    let total_inflow: i64 = inflows.iter().map(|t| t.amount).sum();
    let total_outflow: i64 = outflows.iter().map(|t| t.amount).sum();
    let total_amount = total_inflow + total_outflow;
    if total_amount == 0 && (inflows.len() + outflows.len() > 0) {
        let plan: &mut crate::ynab::Plan = s.user_data().unwrap();
        let txns: Vec<_> = inflows.iter().chain(outflows.iter()).collect();
        let err = plan.reconcile_transactions(&txns);
        if let Err(err) = err {
            s.add_layer(super::util::dialog(&format!("Error: {}", err)))
        } else {
            s.add_layer(super::util::dialog(&format!(
                "Successfully updated {} transactions",
                txns.len()
            )));
            s.call_on_name(
                INFLOWS_TABLE_ID,
                |v: &mut cursive::views::OnEventView<
                    super::txn_table::TxnTableView,
                >| {
                    let v = v.get_inner_mut();
                    for id in txns.iter().map(|t| t.id.clone()) {
                        if let Some(idx) =
                            v.borrow_items().iter().position(|t| t.id == id)
                        {
                            v.remove_item(idx);
                        }
                    }
                    if let Some(row) = v.row()
                        && row >= v.len()
                    {
                        v.set_selected_row(v.len() - 1);
                    }
                },
            )
            .unwrap();
            s.call_on_name(
                OUTFLOWS_TABLE_ID,
                |v: &mut cursive::views::OnEventView<
                    super::txn_table::TxnTableView,
                >| {
                    let v = v.get_inner_mut();
                    for id in txns.iter().map(|t| t.id.clone()) {
                        if let Some(idx) =
                            v.borrow_items().iter().position(|t| t.id == id)
                        {
                            v.remove_item(idx);
                        }
                    }
                    if let Some(row) = v.row()
                        && row >= v.len()
                    {
                        v.set_selected_row(v.len() - 1);
                    }
                },
            )
            .unwrap();
            render_txn_totals(s);
        }
    } else if total_amount != 0 {
        s.add_layer(super::util::dialog(&format!(
            "Selected amount is {}, must be 0",
            crate::ynab::format_amount(total_amount)
        )))
    }
}

fn refresh(s: &mut cursive::Cursive) {
    let plan: &mut crate::ynab::Plan = s.user_data().unwrap();
    let err = plan.refresh();
    if let Err(err) = err {
        s.add_layer(super::util::dialog(&format!("Error: {}", err)));
        return;
    }

    let mut inflows: Vec<_> = plan
        .reimbursables()
        .iter()
        .filter(|t| !t.reimbursed && t.amount > 0)
        .cloned()
        .collect();
    s.call_on_name(
        INFLOWS_TABLE_ID,
        |v: &mut cursive::views::OnEventView<
            super::txn_table::TxnTableView,
        >| {
            let v = v.get_inner_mut();
            let selected: std::collections::HashSet<_> = v
                .borrow_items()
                .iter()
                .filter(|t| t.selected)
                .map(|t| t.id.clone())
                .collect();
            let row = v
                .item()
                .and_then(|idx| v.borrow_item(idx).map(|t| t.id.clone()));
            for t in inflows.iter_mut() {
                if selected.contains(&t.id) {
                    t.selected = true;
                }
            }
            let idx =
                row.and_then(|id| inflows.iter().position(|t| t.id == id));
            v.set_items(inflows);
            if let Some(idx) = idx {
                v.set_selected_item(idx);
            }
        },
    )
    .unwrap();

    let plan: &mut crate::ynab::Plan = s.user_data().unwrap();
    let mut outflows: Vec<_> = plan
        .reimbursables()
        .iter()
        .filter(|t| !t.reimbursed && t.amount <= 0)
        .cloned()
        .collect();
    s.call_on_name(
        OUTFLOWS_TABLE_ID,
        |v: &mut cursive::views::OnEventView<
            super::txn_table::TxnTableView,
        >| {
            let v = v.get_inner_mut();
            let selected: std::collections::HashSet<_> = v
                .borrow_items()
                .iter()
                .filter(|t| t.selected)
                .map(|t| t.id.clone())
                .collect();
            let row = v
                .item()
                .and_then(|idx| v.borrow_item(idx).map(|t| t.id.clone()));
            for t in outflows.iter_mut() {
                if selected.contains(&t.id) {
                    t.selected = true;
                }
            }
            let idx =
                row.and_then(|id| outflows.iter().position(|t| t.id == id));
            v.set_items(outflows);
            if let Some(idx) = idx {
                v.set_selected_item(idx);
            }
        },
    )
    .unwrap();

    render_txn_totals(s);
    render_selected_total(s);
}

fn select(
    v: &mut cursive::views::LinearLayout,
) -> cursive::event::EventResult {
    let idx = v.get_focus_index();
    let child = v.get_child_mut(idx).unwrap();
    child.call_on_any(
        &cursive::view::Selector::Name(INFLOWS_TABLE_ID),
        &mut Box::new(|v: &mut (dyn View + 'static)| {
            v.downcast_mut::<cursive::views::NamedView<
                cursive::views::OnEventView<super::txn_table::TxnTableView>,
            >>()
            .map(|v| v.on_event(cursive::event::Event::Char(' ')));
        }),
    );
    child.call_on_any(
        &cursive::view::Selector::Name(OUTFLOWS_TABLE_ID),
        &mut Box::new(|v: &mut (dyn View + 'static)| {
            v.downcast_mut::<cursive::views::NamedView<
                cursive::views::OnEventView<super::txn_table::TxnTableView>,
            >>()
            .map(|v| v.on_event(cursive::event::Event::Char(' ')));
        }),
    );
    cursive::event::EventResult::with_cb(|s| {
        render_selected_total(s);
    })
}

fn render_txn_totals(s: &mut cursive::Cursive) {
    let inflows: Vec<_> = s
        .call_on_name(
            INFLOWS_TABLE_ID,
            |v: &mut cursive::views::OnEventView<
                super::txn_table::TxnTableView,
            >| {
                v.get_inner_mut()
                    .borrow_items()
                    .iter()
                    .map(|t| t.amount)
                    .collect()
            },
        )
        .unwrap();
    let outflows: Vec<_> = s
        .call_on_name(
            OUTFLOWS_TABLE_ID,
            |v: &mut cursive::views::OnEventView<
                super::txn_table::TxnTableView,
            >| {
                v.get_inner_mut()
                    .borrow_items()
                    .iter()
                    .map(|t| t.amount)
                    .collect()
            },
        )
        .unwrap();
    let inflow: i64 = inflows.iter().sum();
    let outflow: i64 = outflows.iter().sum();
    s.call_on_name(INFLOWS_TOTAL_ID, |v: &mut cursive::views::TextView| {
        let mut sstr =
            cursive::utils::markup::StyledString::plain("Inflows: ");
        sstr.append(crate::ynab::format_amount(inflow));
        sstr.append(format!(
            " ({} transaction{})",
            inflows.len(),
            if inflows.len() == 1 { "" } else { "s" }
        ));
        v.set_content(sstr);
    });
    s.call_on_name(OUTFLOWS_TOTAL_ID, |v: &mut cursive::views::TextView| {
        let mut sstr =
            cursive::utils::markup::StyledString::plain("Outflows: ");
        sstr.append(crate::ynab::format_amount(outflow));
        sstr.append(format!(
            " ({} transaction{})",
            outflows.len(),
            if outflows.len() == 1 { "" } else { "s" }
        ));
        v.set_content(sstr);
    });
}

fn render_selected_total(s: &mut cursive::Cursive) {
    let inflows: Vec<_> = s
        .call_on_name(
            INFLOWS_TABLE_ID,
            |v: &mut cursive::views::OnEventView<
                super::txn_table::TxnTableView,
            >| {
                v.get_inner_mut()
                    .borrow_items()
                    .iter()
                    .filter(|t| t.selected)
                    .map(|t| t.amount)
                    .collect()
            },
        )
        .unwrap();
    let outflows: Vec<_> = s
        .call_on_name(
            OUTFLOWS_TABLE_ID,
            |v: &mut cursive::views::OnEventView<
                super::txn_table::TxnTableView,
            >| {
                v.get_inner_mut()
                    .borrow_items()
                    .iter()
                    .filter(|t| t.selected)
                    .map(|t| t.amount)
                    .collect()
            },
        )
        .unwrap();
    let outflow: i64 = outflows.iter().sum();
    let inflow: i64 = inflows.iter().sum();
    let amount = outflow + inflow;
    s.call_on_name(SELECTED_TOTAL_ID, |v: &mut cursive::views::TextView| {
        let mut sstr =
            cursive::utils::markup::StyledString::plain("Selected: ");
        let color = if amount == 0 && outflows.len() + inflows.len() != 0 {
            cursive::theme::Color::Dark(cursive::theme::BaseColor::Green)
        } else {
            cursive::theme::Color::TerminalDefault
        };
        sstr.append(cursive::utils::markup::StyledString::styled(
            crate::ynab::format_amount(amount),
            color,
        ));
        sstr.append(format!(
            " ({} transaction{}",
            outflows.len() + inflows.len(),
            if outflows.len() + inflows.len() == 1 {
                ") "
            } else {
                "s)"
            }
        ));
        v.set_content(sstr);
    });
}
