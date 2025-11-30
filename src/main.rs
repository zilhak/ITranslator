mod config;
mod tray;
mod ui;
mod hotkey;

use eframe::egui;
use config::AppConfig;
use tray::{SystemTray, TrayMessage};
use ui::SettingsWindow;
use hotkey::{HotkeyManager, HotkeyAction};
use std::sync::{Arc, Mutex};

struct InstantTranslatorApp {
    settings_window: SettingsWindow,
    tray: Arc<Mutex<SystemTray>>,
    hotkey_manager: Arc<Mutex<HotkeyManager>>,
}

impl InstantTranslatorApp {
    fn new(cc: &eframe::CreationContext<'_>, config: AppConfig) -> Self {
        // 트레이 생성
        let tray = SystemTray::new().expect("Failed to create system tray");

        // 단축키 관리자 생성
        let hotkey_manager = HotkeyManager::new().expect("Failed to create hotkey manager");

        Self {
            settings_window: SettingsWindow::new(config),
            tray: Arc::new(Mutex::new(tray)),
            hotkey_manager: Arc::new(Mutex::new(hotkey_manager)),
        }
    }
}

impl eframe::App for InstantTranslatorApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // 트레이 이벤트 처리
        if let Ok(tray) = self.tray.lock() {
            if let Some(msg) = tray.poll_events() {
                match msg {
                    TrayMessage::ShowSettings => {
                        frame.set_visible(true);
                        self.settings_window.should_close = false;
                    }
                    TrayMessage::Quit => {
                        frame.close();
                    }
                }
            }
        }

        // 단축키 이벤트 처리
        if let Ok(hotkey_manager) = self.hotkey_manager.lock() {
            if let Some(action) = hotkey_manager.poll_events() {
                match action {
                    HotkeyAction::Translate => {
                        println!("🌐 번역 단축키 감지! (Ctrl+Shift+T)");
                        // TODO: 번역 팝업 표시
                    }
                    HotkeyAction::Dictionary => {
                        println!("📖 사전 단축키 감지! (Ctrl+Shift+D)");
                        // TODO: 사전 팝업 표시
                    }
                    HotkeyAction::Smart => {
                        println!("🧠 스마트 모드 단축키 감지! (Ctrl+Shift+S)");
                        // TODO: 스마트 모드 팝업 표시
                    }
                }
            }
        }

        // 설정 UI 표시
        self.settings_window.show(ctx);

        // X 버튼 처리
        if self.settings_window.should_close {
            if self.settings_window.config.minimize_to_tray {
                // 트레이로 최소화
                frame.set_visible(false);
                self.settings_window.should_close = false;
            } else {
                // 프로그램 종료
                frame.close();
            }
        }

        // UI 업데이트 지속
        ctx.request_repaint();
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        println!("프로그램 종료");
    }
}

fn main() -> anyhow::Result<()> {
    // 설정 로드
    let config = AppConfig::load()?;
    let show_window = config.show_settings_on_startup;

    println!("🚀 Instant Translator 시작");
    println!("📁 설정 파일: {:?}", AppConfig::config_path());
    println!("⌨️  단축키:");
    println!("   번역: {}", config.translate_hotkey);
    println!("   사전: {}", config.dictionary_hotkey);
    println!("   스마트: {}", config.smart_hotkey);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([500.0, 450.0])
            .with_resizable(false)
            .with_visible(show_window), // 설정에 따라 창 표시
        ..Default::default()
    };

    eframe::run_native(
        "Instant Translator",
        options,
        Box::new(|cc| Ok(Box::new(InstantTranslatorApp::new(cc, config)))),
    )?;

    Ok(())
}
