use chrono::NaiveDate;
use eframe::egui;
use egui_extras::DatePickerButton;
use jiff::{ToSpan, Zoned, civil::Date};

// Replace `MercurioFilterInput` below with your actual types exported by `entity`,
// e.g. `use entity::MercurioFilter;` or `use entity::mercurio::LogQueryFilter;`.
#[derive(Debug, Default, Clone)]
struct LocalFilterDraft {
    start_date: Option<Date>,
    end_date: Option<Date>,
    row_nature: String,
    function_name: String,
    log_content: String,
}

impl LocalFilterDraft {
    fn trimmed_or_none(value: &str) -> Option<String> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        }
    }

    fn has_any_filter(&self) -> bool {
        self.start_date.is_some()
            || self.end_date.is_some()
            || Self::trimmed_or_none(&self.row_nature).is_some()
            || Self::trimmed_or_none(&self.function_name).is_some()
            || Self::trimmed_or_none(&self.log_content).is_some()
    }

    fn build_sql_preview(&self) -> String {
        if !self.has_any_filter() {
            return "SELECT * FROM logging.mercurio ORDER BY when_time DESC LIMIT 2;".to_owned();
        }

        let mut sql = String::from("SELECT * FROM logging.mercurio el WHERE 1=1");

        if let Some(start) = self.start_date {
            sql.push_str(&format!("\n  AND el.when_time >= '{} 00:00:00'", start));
        }

        if let Some(end) = self.end_date {
            let exclusive_end = end.saturating_add(1.day());
            sql.push_str(&format!(
                "\n  AND el.when_time < '{} 00:00:00'",
                exclusive_end
            ));
        }

        if let Some(n) = Self::trimmed_or_none(&self.row_nature) {
            sql.push_str(&format!(
                "\n  AND el.row_nature = '{}'",
                n.replace('\'', "''")
            ));
        }
        if let Some(f) = Self::trimmed_or_none(&self.function_name) {
            sql.push_str(&format!(
                "\n  AND el.function_name = '{}'",
                f.replace('\'', "''")
            ));
        }
        if let Some(c) = Self::trimmed_or_none(&self.log_content) {
            sql.push_str(&format!(
                "\n  AND el.log_content LIKE '%{}%'",
                c.replace('\'', "''")
            ));
        }

        sql.push_str("\nORDER BY el.when_time DESC;");
        sql
    }
}

struct MercurioUiApp {
    draft: LocalFilterDraft,
    sql_preview: String,
    status_message: String,
}

impl Default for MercurioUiApp {
    fn default() -> Self {
        let draft = LocalFilterDraft::default();
        let sql_preview = draft.build_sql_preview();
        Self {
            draft,
            sql_preview,
            status_message: "Empty filters selected -> default latest-2 query.".to_owned(),
        }
    }
}

impl MercurioUiApp {
    fn apply_filters(&mut self) {
        // Construct your `entity` struct here from `self.draft`:
        // let _entity_filter = entity::YourFilterStruct { ... };
        self.sql_preview = self.draft.build_sql_preview();
        self.status_message = "Updated query preview from filter text boxes.".to_owned();
    }

    fn clear_filters(&mut self) {
        self.draft = LocalFilterDraft::default();
        self.sql_preview = self.draft.build_sql_preview();
        self.status_message = "Cleared filters -> restored default query.".to_owned();
    }
}

impl eframe::App for MercurioUiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Mercurio Log Query Builder (Native UI)");
            ui.add_space(8.0);

            let today: Date = Zoned::now().date();

            egui::Grid::new("mercurio_filter_grid")
                .num_columns(2)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    let today: Date = Zoned::now().date();

                    ui.label("start_date:");
                    ui.horizontal(|ui| {
                        let mut picked: Date = self.draft.start_date.unwrap_or(today);
                        let resp = ui.add(
                            DatePickerButton::new(&mut picked)
                                .id_salt("start_date_picker")
                                .highlight_weekends(true),
                        );
                        if resp.changed() || (self.draft.start_date.is_none() && resp.clicked()) {
                            self.draft.start_date = Some(picked);
                        }
                        if self.draft.start_date.is_some() && ui.small_button("Clear").clicked() {
                            self.draft.start_date = None;
                        }
                    });
                    ui.end_row();

                    ui.label("end_date:");
                    ui.horizontal(|ui| {
                        let mut picked: Date = self.draft.end_date.or(self.draft.start_date).unwrap_or(today);
                        let resp = ui.add(
                            DatePickerButton::new(&mut picked)
                                .id_salt("end_date_picker")
                                .highlight_weekends(true),
                        );
                        if resp.changed() || (self.draft.end_date.is_none() && resp.clicked()) {
                            self.draft.end_date = Some(picked);
                        }
                        if self.draft.end_date.is_some() && ui.small_button("Clear").clicked() {
                            self.draft.end_date = None;
                        }
                    });
                    ui.end_row();

                    ui.label("row_nature:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.draft.row_nature)
                            .hint_text("e.g. Rust or C/C++"),
                    );
                    ui.end_row();

                    ui.label("function_name:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.draft.function_name)
                            .hint_text("e.g. main"),
                    );
                    ui.end_row();

                    ui.label("log_content LIKE:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.draft.log_content)
                            .hint_text("e.g. Pugi"),
                    );
                    ui.end_row();
                });

            ui.add_space(10.0);

            ui.horizontal(|ui| {
                if ui.button("Generate SQL").clicked() {
                    self.apply_filters();
                }
                if ui.button("Clear All").clicked() {
                    self.clear_filters();
                }
            });

            ui.add_space(8.0);
            ui.label(&self.status_message);
            ui.separator();

            ui.label("Generated SQL Preview:");
            ui.add_space(4.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.monospace(&self.sql_preview);
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "BrikoR - Mercurio Native UI",
        options,
        Box::new(|_cc| Ok(Box::new(MercurioUiApp::default()))),
    )
}