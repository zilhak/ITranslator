use eframe::egui;
use crate::config::AppConfig;

pub struct SettingsWindow {
    pub config: AppConfig,
    pub should_close: bool,
    config_saved: bool,
}

impl SettingsWindow {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config,
            should_close: false,
            config_saved: false,
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("⚙️ Instant Translator 설정");
            ui.add_space(10.0);

            ui.separator();
            ui.add_space(10.0);

            // 단축키 설정
            ui.label("🎹 단축키 설정");
            ui.add_space(5.0);

            egui::Grid::new("hotkey_grid")
                .num_columns(2)
                .spacing([40.0, 8.0])
                .show(ui, |ui| {
                    ui.label("번역:");
                    ui.text_edit_singleline(&mut self.config.translate_hotkey);
                    ui.end_row();

                    ui.label("사전:");
                    ui.text_edit_singleline(&mut self.config.dictionary_hotkey);
                    ui.end_row();

                    ui.label("스마트 모드:");
                    ui.text_edit_singleline(&mut self.config.smart_hotkey);
                    ui.end_row();
                });

            ui.add_space(15.0);
            ui.separator();
            ui.add_space(10.0);

            // 동작 설정
            ui.label("⚙️ 동작 설정");
            ui.add_space(5.0);

            ui.checkbox(&mut self.config.minimize_to_tray, "X 버튼 클릭 시 트레이로 최소화 (체크 해제 시 종료)");
            ui.checkbox(&mut self.config.show_settings_on_startup, "프로그램 시작 시 설정창 표시");

            ui.add_space(15.0);
            ui.separator();
            ui.add_space(10.0);

            // API 키 설정
            ui.label("🔑 번역 API 설정");
            ui.add_space(5.0);

            ui.horizontal(|ui| {
                ui.label("DeepL API Key:");
                ui.text_edit_singleline(&mut self.config.deepl_api_key);
            });

            ui.add_space(5.0);
            ui.label("💡 무료: https://www.deepl.com/ko/pro-api");

            ui.add_space(20.0);

            // 저장 성공 메시지
            if self.config_saved {
                ui.horizontal(|ui| {
                    ui.label("✅");
                    ui.colored_label(egui::Color32::GREEN, "설정이 저장되었습니다!");
                });
                ui.add_space(10.0);
            }

            // 버튼
            ui.horizontal(|ui| {
                if ui.button("💾 저장").clicked() {
                    if let Err(e) = self.config.save() {
                        eprintln!("설정 저장 실패: {}", e);
                    } else {
                        self.config_saved = true;
                        println!("설정 저장됨: {:?}", AppConfig::config_path());
                    }
                }

                if ui.button("❌ 닫기").clicked() {
                    self.should_close = true;
                }
            });
        });
    }
}
