use cursive::CursiveExt as _;

pub struct App {
    cursive: cursive::Cursive,
}

impl App {
    pub fn new(plan: crate::ynab::Plan) -> Self {
        let mut app = cursive::Cursive::default();
        let term_width = crossterm::terminal::size().unwrap().0;
        app.set_theme(Self::theme());
        app.add_global_callback('q', |s| s.quit());

        let mut layout = cursive::views::LinearLayout::vertical();
        layout.add_child(cursive::views::TextView::new(format!(
            "Plan: {} ({})\n{}",
            plan.name(),
            plan.id(),
            "=".repeat(term_width.into()),
        )));

        layout.add_child(crate::views::TxnTables::new("txn_tables", &plan));

        app.set_user_data(plan);
        app.add_fullscreen_layer(layout);

        Self { cursive: app }
    }

    pub fn run(&mut self) {
        self.cursive.run();
    }

    fn theme() -> cursive::theme::Theme {
        let mut palette = cursive::theme::Palette::default();
        palette[cursive::theme::PaletteColor::Background] =
            cursive::theme::Color::TerminalDefault;
        palette[cursive::theme::PaletteColor::View] =
            cursive::theme::Color::TerminalDefault;
        palette[cursive::theme::PaletteColor::Primary] =
            cursive::theme::Color::TerminalDefault;
        cursive::theme::Theme {
            shadow: false,
            borders: cursive::theme::BorderStyle::Simple,
            palette,
        }
    }
}
