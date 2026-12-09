use eframe::egui;
use egui_extras::{Column, DatePickerButton, TableBuilder};
use entity::{MercurioFilter, MercurioLogRow, fetch_mercurio_logs};
use jiff::{Zoned, civil::Date};

#[derive(Debug, Default, Clone)]
struct UiFilterDraft {
    start_date: Option<Date>,
    end_date: Option<Date>,
    row_nature: String,
    function_name: String,
    log_content: String,
}

impl UiFilterDraft {
    fn clean_opt(value: &str) -> Option<String> {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    }

    fn to_entity_filter(&self) -> MercurioFilter {
        MercurioFilter {
            start_date: self.start_date,
            end_date: self.end_date,
            row_nature: Self::clean_opt(&self.row_nature),
            function_name: Self::clean_opt(&self.function_name),
            log_content_like: Self::clean_opt(&self.log_content),
            default_limit: Some(2),
        }
    }
}

struct MercurioApp {
    draft: UiFilterDraft,
    sql_preview: String,
    status_message: String,
    rows: Result<Vec<MercurioLogRow>, String>,
}

impl MercurioApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let draft = UiFilterDraft::default();
        let filter = draft.to_entity_filter();
        let built = filter.build_parameterized_sql();
        let rows = fetch_mercurio_logs(&filter);

        Self {
            draft,
            sql_preview: format!("{}\n-- binds: {:?}", built.sql, built.bind_values),
            status_message: "Loaded initial rows via entity::fetch_mercurio_logs.".to_owned(),
            rows,
        }
    }

    fn run_query(&mut self, status: &str) {
        let filter = self.draft.to_entity_filter();
        let built = filter.build_parameterized_sql();
        self.sql_preview = format!("{}\n-- binds: {:?}", built.sql, built.bind_values);
        self.rows = fetch_mercurio_logs(&filter);
        self.status_message = status.to_owned();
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
                    let mut picked: Date = self
                        .draft
                        .end_date
                        .or(self.draft.start_date)
                        .unwrap_or(today);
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
            if ui.button("Apply & Query").clicked() {
                self.run_query("Executed filtered query via entity.");
            }
            if ui.button("Clear All").clicked() {
                self.draft = UiFilterDraft::default();
                self.run_query("Cleared filters -> ran default query via entity.");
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