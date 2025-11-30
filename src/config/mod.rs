use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// 번역 단축키 (기본: Ctrl+Shift+T)
    pub translate_hotkey: String,

    /// 사전 단축키 (기본: Ctrl+Shift+D)
    pub dictionary_hotkey: String,

    /// 스마트 모드 단축키 (기본: Ctrl+Shift+S)
    pub smart_hotkey: String,

    /// X 버튼 클릭 시 트레이로 최소화 (false면 종료)
    pub minimize_to_tray: bool,

    /// 시작 시 설정창 표시
    pub show_settings_on_startup: bool,

    /// 번역 API 키 (DeepL)
    pub deepl_api_key: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            translate_hotkey: "Ctrl+Shift+T".to_string(),
            dictionary_hotkey: "Ctrl+Shift+D".to_string(),
            smart_hotkey: "Ctrl+Shift+S".to_string(),
            minimize_to_tray: true,
            show_settings_on_startup: true,
            deepl_api_key: String::new(),
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        let config_dir = directories::ProjectDirs::from("com", "instant-translator", "InstantTranslator")
            .expect("Failed to get config directory")
            .config_dir()
            .to_path_buf();

        fs::create_dir_all(&config_dir).ok();
        config_dir.join("config.json")
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_path();

        if !path.exists() {
            let config = Self::default();
            config.save()?;
            return Ok(config);
        }

        let content = fs::read_to_string(path)?;
        let config: AppConfig = serde_json::from_str(&content)?;
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path();
        let content = serde_json::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }
}
