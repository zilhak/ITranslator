use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyManager, GlobalHotKeyEvent,
};
use anyhow::Result;

pub enum HotkeyAction {
    Translate,
    Dictionary,
    Smart,
}

pub struct HotkeyManager {
    manager: GlobalHotKeyManager,
    translate_id: u32,
    dictionary_id: u32,
    smart_id: u32,
}

impl HotkeyManager {
    pub fn new() -> Result<Self> {
        let manager = GlobalHotKeyManager::new()?;

        // 기본 단축키 등록
        // Ctrl+Shift+T
        let translate_hotkey = HotKey::new(
            Some(Modifiers::CONTROL | Modifiers::SHIFT),
            Code::KeyT,
        );

        // Ctrl+Shift+D
        let dictionary_hotkey = HotKey::new(
            Some(Modifiers::CONTROL | Modifiers::SHIFT),
            Code::KeyD,
        );

        // Ctrl+Shift+S
        let smart_hotkey = HotKey::new(
            Some(Modifiers::CONTROL | Modifiers::SHIFT),
            Code::KeyS,
        );

        manager.register(translate_hotkey)?;
        manager.register(dictionary_hotkey)?;
        manager.register(smart_hotkey)?;

        Ok(Self {
            manager,
            translate_id: translate_hotkey.id(),
            dictionary_id: dictionary_hotkey.id(),
            smart_id: smart_hotkey.id(),
        })
    }

    pub fn poll_events(&self) -> Option<HotkeyAction> {
        if let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            let id = event.id;

            if id == self.translate_id {
                return Some(HotkeyAction::Translate);
            } else if id == self.dictionary_id {
                return Some(HotkeyAction::Dictionary);
            } else if id == self.smart_id {
                return Some(HotkeyAction::Smart);
            }
        }
        None
    }

    // TODO: 설정에서 단축키 변경 시 재등록 기능 추가
    pub fn update_hotkeys(&mut self, _config: &crate::config::AppConfig) -> Result<()> {
        // 향후 구현: 기존 단축키 해제 후 새로운 단축키 등록
        Ok(())
    }
}
