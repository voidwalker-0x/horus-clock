use crate::storage::log_event;
use tray_icon::menu::{Menu, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

const ICON_32_RGBA: &[u8] = include_bytes!("../assets/icon_32.rgba");

pub struct TrayHandles {
    pub _tray: TrayIcon,
    pub open_id: MenuId,
    pub compact_id: MenuId,
    pub quit_id: MenuId,
}

pub fn load_window_icon() -> Option<tao::window::Icon> {
    tao::window::Icon::from_rgba(ICON_32_RGBA.to_vec(), 32, 32).ok()
}

pub fn create_tray(lang: &str) -> Option<TrayHandles> {
    let icon = match Icon::from_rgba(ICON_32_RGBA.to_vec(), 32, 32) {
        Ok(i) => i,
        Err(err) => {
            log_event(
                "ERROR",
                "tray::create_tray",
                &format!("failed to create tray icon from RGBA: {err}"),
            );
            return None;
        }
    };

    let (lbl_open, lbl_compact, lbl_quit) = match lang {
        "pt-BR" => ("Abrir Horus", "Modo compacto", "Sair do Horus"),
        "es" => ("Abrir Horus", "Modo compacto", "Salir de Horus"),
        "fr" => ("Ouvrir Horus", "Mode compact", "Quitter Horus"),
        _ => ("Open Horus", "Compact mode", "Quit Horus"),
    };

    let menu = Menu::new();
    let item_open = MenuItem::new(lbl_open, true, None);
    let item_compact = MenuItem::new(lbl_compact, true, None);
    let item_quit = MenuItem::new(lbl_quit, true, None);

    let open_id = item_open.id().clone();
    let compact_id = item_compact.id().clone();
    let quit_id = item_quit.id().clone();

    let _ = menu.append(&item_open);
    let _ = menu.append(&item_compact);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&item_quit);

    match TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Horus")
        .with_icon(icon)
        .build()
    {
        Ok(tray) => Some(TrayHandles {
            _tray: tray,
            open_id,
            compact_id,
            quit_id,
        }),
        Err(err) => {
            log_event(
                "ERROR",
                "tray::create_tray",
                &format!("failed to build system tray icon: {err}"),
            );
            None
        }
    }
}
