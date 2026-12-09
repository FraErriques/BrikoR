use eframe::egui;
use egui_extras::{Column, DatePickerButton, TableBuilder};
use jiff::{ToSpan, Zoned, civil::Date};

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

#[derive(Debug, Clone)]
pub struct MercurioLogRow {
    pub id: i64,
    pub when_time: String,
    pub row_nature: String,
    pub stack_depth: i32,
    pub function_name: String,
    pub log_content: String,
}

/// Temporary query helper — move this function and `MercurioLogRow`
/// into your `entity` crate once verified.
fn load_mercurio_latest(limit: usize) -> Result<Vec<MercurioLogRow>, String> {
    let _ = limit;

    Ok(vec![
        MercurioLogRow {
            id: 467,
            when_time: "2026-12-04 13:31:04.000 +0100".to_string(),
            row_nature: "Rust".to_string(),
            stack_depth: 1,
            function_name: "main".to_string(),
            log_content: "namespace nesting==db.schema==logging.log".to_string(),
        },
        MercurioLogRow {
            id: 466,
            when_time: "2026-12-04 13:31:01.000 +0100".to_string(),
            row_nature: "Rust".to_string(),
            stack_depth: 1,
            function_name: "main".to_string(),
            log_content: "namespace nesting==db.schema==logging.log".to_string(),
        },
    ])
}

struct MercurioApp {
    draft: LocalFilterDraft,
    sql_preview: String,
    status_message: String,
    rows: Result<Vec<MercurioLogRow>, String>,
}

impl MercurioApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let draft = LocalFilterDraft::default();
        let sql_preview = draft.build_sql_preview();
        let rows = load_mercurio_latest(2);

        Self {
            draft,
            sql_preview,
            status_message: "Loaded default latest-2 rows on startup.".to_owned(),
            rows,
        }
    }

    fn apply_filters(&mut self) {
        self.sql_preview = self.draft.build_sql_preview();
        // Hook your `entity` query here using `self.draft` and update `self.rows`
        self.rows = load_mercurio_latest(2);
        self.status_message = "Updated SQL preview and refreshed resultset.".to_owned();
    }

    fn clear_filters(&mut self) {
        self.draft = LocalFilterDraft::default();
        self.sql_preview = self.draft.build_sql_preview();
        self.rows = load_mercurio_latest(2);
        self.status_message = "Cleared filters -> restored default query.".to_owned();
    }

    fn render_filter_form(&mut self, ui: &mut egui::Ui) {
        let today: Date = Zoned::now().date();

        egui::Grid::new("mercurio_filter_grid")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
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
                    let mut picked: Date =
                        self.draft.end_date.or(self.draft.start_date).unwrap_or(today);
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

        ui.add_space(8.0);

        ui.horizontal(|ui| {
            if ui.button("Generate SQL & Run").clicked() {
                self.apply_filters();
            }
            if ui.button("Clear All").clicked() {
                self.clear_filters();
            }
            if ui.button("Reload").clicked() {
                self.rows = load_mercurio_latest(2);
                self.status_message = "Reloaded rows.".to_owned();
            }
        });

        ui.add_space(6.0);
        ui.label(&self.status_message);

        ui.add_space(4.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.monospace(&self.sql_preview);
        });
    }

    fn render_grid(&self, ui: &mut egui::Ui, rows: &[MercurioLogRow]) {
        let headers = [
            "id",
            "when_time",
            "row_nature",
            "stack_depth",
            "function_name",
            "log_content",
        ];

        TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::initial(70.0).at_least(50.0))
            .column(Column::initial(220.0).at_least(140.0))
            .column(Column::initial(95.0).at_least(70.0))
            .column(Column::initial(100.0).at_least(70.0))
            .column(Column::initial(130.0).at_least(90.0))
            .column(Column::remainder().at_least(180.0))
            .header(24.0, |mut header| {
                for title in headers {
                    header.col(|ui| {
                        ui.strong(title);
                    });
                }
            })
            .body(|body| {
                body.rows(22.0, rows.len(), |mut row| {
                    let item = &rows[row.index()];
                    row.col(|ui| {
                        ui.label(item.id.to_string());
                    });
                    row.col(|ui| {
                        ui.label(&item.when_time);
                    });
                    row.col(|ui| {
                        ui.label(&item.row_nature);
                    });
                    row.col(|ui| {
                        ui.label(item.stack_depth.to_string());
                    });
                    row.col(|ui| {
                        ui.label(&item.function_name);
                    });
                    row.col(|ui| {
                        ui.label(&item.log_content);
                    });
                });
            });
    }
}

impl eframe::App for MercurioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Mercurio Log Query Builder & Grid");
            ui.add_space(6.0);

            self.render_filter_form(ui);

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            match &self.rows {
                Ok(data) => self.render_grid(ui, data),
                Err(err) => {
                    ui.colored_label(egui::Color32::RED, format!("Query failed: {err}"));
                }
            }
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "BrikoR - Mercurio Native UI",
        options,
        Box::new(|cc| Ok(Box::new(MercurioApp::new(cc)))),
    )
}