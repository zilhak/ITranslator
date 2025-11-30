use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    TrayIcon, TrayIconBuilder, Icon,
};
use std::sync::mpsc::{channel, Receiver};

pub enum TrayMessage {
    ShowSettings,
    Quit,
}

pub struct SystemTray {
    _tray_icon: TrayIcon,
    menu_receiver: Receiver<MenuEvent>,
}

impl SystemTray {
    pub fn new() -> anyhow::Result<Self> {
        let (menu_tx, menu_rx) = channel();

        // 메뉴 생성
        let menu = Menu::new();
        let settings_item = MenuItem::new("설정", true, None);
        let quit_item = MenuItem::new("종료", true, None);

        menu.append(&settings_item)?;
        menu.append(&quit_item)?;

        // 메뉴 이벤트 핸들러
        MenuEvent::set_event_handler(Some(move |event| {
            menu_tx.send(event).ok();
        }));

        // 트레이 아이콘 생성 (기본 아이콘)
        let icon = Self::create_default_icon();

        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Instant Translator")
            .with_icon(icon)
            .build()?;

        Ok(Self {
            _tray_icon: tray_icon,
            menu_receiver: menu_rx,
        })
    }

    pub fn poll_events(&self) -> Option<TrayMessage> {
        if let Ok(event) = self.menu_receiver.try_recv() {
            match event.id.0.as_str() {
                "설정" => return Some(TrayMessage::ShowSettings),
                "종료" => return Some(TrayMessage::Quit),
                _ => {}
            }
        }
        None
    }

    fn create_default_icon() -> Icon {
        // 32x32 빨간색 원 아이콘 (임시)
        let rgba = {
            let size = 32u32;
            let mut data = vec![0u8; (size * size * 4) as usize];

            for y in 0..size {
                for x in 0..size {
                    let dx = x as f32 - 16.0;
                    let dy = y as f32 - 16.0;
                    let dist = (dx * dx + dy * dy).sqrt();

                    let idx = ((y * size + x) * 4) as usize;
                    if dist < 14.0 {
                        data[idx] = 255;     // R
                        data[idx + 1] = 100; // G
                        data[idx + 2] = 100; // B
                        data[idx + 3] = 255; // A
                    }
                }
            }
            data
        };

        Icon::from_rgba(rgba, 32, 32).expect("Failed to create icon")
    }
}
