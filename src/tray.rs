use crate::config::{Config, OutputFormat};
use crate::WM_APP_TRAY_EVENT;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tray_icon::menu::{
    CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu,
};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    ToggleEnabled,
    ToggleTextToFile,
    RestoreOriginal,
    SelectFormat(OutputFormat),
    PickProjectFolder,
    SelectRecentProject(usize),
    OpenOutputFolder,
    OpenSettings,
    Quit,
}

pub struct TrayController {
    tray_icon: TrayIcon,
    toggle_item: MenuItem,
    text_toggle_item: CheckMenuItem,
    restore_item: MenuItem,
    fmt_webp_item: CheckMenuItem,
    fmt_jpeg_item: CheckMenuItem,
    fmt_png_item: CheckMenuItem,
    recent_items: Vec<CheckMenuItem>,
    recent_ids: Vec<MenuId>,
    id_toggle: MenuId,
    id_text_toggle: MenuId,
    id_restore: MenuId,
    id_webp: MenuId,
    id_jpeg: MenuId,
    id_png: MenuId,
    id_pick_project: MenuId,
    id_folder: MenuId,
    id_settings: MenuId,
    id_quit: MenuId,
    pending_events: Arc<Mutex<VecDeque<MenuId>>>,
}

const TRAY_WHITE_PNG: &[u8] = include_bytes!("../assets/clip-tray-white-32.png");
const TRAY_BLACK_PNG: &[u8] = include_bytes!("../assets/clip-tray-black-32.png");

fn system_uses_light_taskbar() -> bool {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let subkey: Vec<u16> = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let name: Vec<u16> = "SystemUsesLightTheme"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut data: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast(),
            &mut size,
        )
    };
    status == 0 && data == 1
}

fn generate_tray_icon(active: bool) -> Result<Icon, String> {
    let bytes = if system_uses_light_taskbar() {
        TRAY_BLACK_PNG
    } else {
        TRAY_WHITE_PNG
    };
    let mut rgba = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|e| format!("Failed to decode tray icon PNG: {e}"))?
        .to_rgba8();

    if !active {
        for px in rgba.pixels_mut() {
            px[3] = ((px[3] as u16 * 115) / 255) as u8;
        }
    }

    let (width, height) = rgba.dimensions();
    Icon::from_rgba(rgba.into_raw(), width, height)
        .map_err(|e| format!("Failed to build tray icon: {e}"))
}

fn sync_recent_menu_items(items: &[CheckMenuItem], config: &Config) {
    for (i, item) in items.iter().enumerate() {
        if let Some(dir) = config.recent_project_dirs.get(i) {
            let name = dir
                .file_name()
                .and_then(|n| n.to_str())
                .map(ToString::to_string)
                .unwrap_or_else(|| dir.to_string_lossy().into_owned());
            item.set_text(name);
            item.set_enabled(true);
            item.set_checked(config.active_project_dir.as_ref() == Some(dir));
        } else {
            item.set_text(if i == 0 { "(No recent projects)" } else { "—" });
            item.set_enabled(false);
            item.set_checked(false);
        }
    }
}

impl TrayController {
    pub fn new(main_hwnd: HWND, config: &Config) -> Result<Self, String> {
        let menu = Menu::new();
        let toggle_label = if config.enabled {
            "Pause Image Optimize"
        } else {
            "Resume Image Optimize"
        };
        let toggle_item = MenuItem::new(toggle_label, true, None);
        let text_toggle_item = CheckMenuItem::new(
            "Text -> @file (Antigravity)",
            true,
            config.text_to_file_enabled,
            None,
        );
        let restore_item = MenuItem::new("Restore Original", false, None);

        let fmt_webp_item =
            CheckMenuItem::new("Format: WebP", true, config.format == OutputFormat::WebP, None);
        let fmt_jpeg_item =
            CheckMenuItem::new("Format: JPEG", true, config.format == OutputFormat::Jpeg, None);
        let fmt_png_item =
            CheckMenuItem::new("Format: PNG", true, config.format == OutputFormat::Png, None);

        let project_submenu = Submenu::new("Antigravity Project", true);
        let pick_project_item = MenuItem::new("Select Project Folder...", true, None);
        let _ = project_submenu.append(&pick_project_item);
        let _ = project_submenu.append(&PredefinedMenuItem::separator());

        let mut recent_items = Vec::with_capacity(5);
        let mut recent_ids = Vec::with_capacity(5);
        for _ in 0..5 {
            let item = CheckMenuItem::new("—", false, false, None);
            recent_ids.push(item.id().clone());
            let _ = project_submenu.append(&item);
            recent_items.push(item);
        }
        sync_recent_menu_items(&recent_items, config);

        let folder_item = MenuItem::new("Open Output Folder", true, None);
        let settings_item = MenuItem::new("Settings...", true, None);
        let quit_item = MenuItem::new("Quit", true, None);

        menu.append(&toggle_item)
            .and_then(|_| menu.append(&text_toggle_item))
            .and_then(|_| menu.append(&restore_item))
            .and_then(|_| menu.append(&PredefinedMenuItem::separator()))
            .and_then(|_| menu.append(&fmt_webp_item))
            .and_then(|_| menu.append(&fmt_jpeg_item))
            .and_then(|_| menu.append(&fmt_png_item))
            .and_then(|_| menu.append(&PredefinedMenuItem::separator()))
            .and_then(|_| menu.append(&project_submenu))
            .and_then(|_| menu.append(&folder_item))
            .and_then(|_| menu.append(&settings_item))
            .and_then(|_| menu.append(&quit_item))
            .map_err(|e| format!("Failed to build tray menu: {e}"))?;

        let icon = generate_tray_icon(config.enabled || config.text_to_file_enabled)?;
        let tooltip = if config.enabled {
            format!("Clip ({})", config.format.label())
        } else {
            "Clip (Paused)".to_string()
        };

        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(tooltip)
            .with_icon(icon)
            .build()
            .map_err(|e| format!("Failed to create TrayIcon: {e}"))?;

        let pending_events = Arc::new(Mutex::new(VecDeque::new()));
        let queue_clone = Arc::clone(&pending_events);
        let hwnd_raw = main_hwnd as isize;
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            if let Ok(mut q) = queue_clone.lock() {
                q.push_back(event.id);
            }
            unsafe {
                PostMessageW(hwnd_raw as HWND, WM_APP_TRAY_EVENT, 0, 0);
            }
        }));

        Ok(Self {
            tray_icon,
            id_toggle: toggle_item.id().clone(),
            id_text_toggle: text_toggle_item.id().clone(),
            id_restore: restore_item.id().clone(),
            id_webp: fmt_webp_item.id().clone(),
            id_jpeg: fmt_jpeg_item.id().clone(),
            id_png: fmt_png_item.id().clone(),
            id_pick_project: pick_project_item.id().clone(),
            id_folder: folder_item.id().clone(),
            id_settings: settings_item.id().clone(),
            id_quit: quit_item.id().clone(),
            toggle_item,
            text_toggle_item,
            restore_item,
            fmt_webp_item,
            fmt_jpeg_item,
            fmt_png_item,
            recent_items,
            recent_ids,
            pending_events,
        })
    }

    pub fn drain_actions(&self) -> Vec<TrayAction> {
        let mut actions = Vec::new();
        let Ok(mut q) = self.pending_events.lock() else {
            return actions;
        };
        while let Some(id) = q.pop_front() {
            if id == self.id_toggle {
                actions.push(TrayAction::ToggleEnabled);
            } else if id == self.id_text_toggle {
                actions.push(TrayAction::ToggleTextToFile);
            } else if id == self.id_restore {
                actions.push(TrayAction::RestoreOriginal);
            } else if id == self.id_webp {
                actions.push(TrayAction::SelectFormat(OutputFormat::WebP));
            } else if id == self.id_jpeg {
                actions.push(TrayAction::SelectFormat(OutputFormat::Jpeg));
            } else if id == self.id_png {
                actions.push(TrayAction::SelectFormat(OutputFormat::Png));
            } else if id == self.id_pick_project {
                actions.push(TrayAction::PickProjectFolder);
            } else if id == self.id_folder {
                actions.push(TrayAction::OpenOutputFolder);
            } else if id == self.id_settings {
                actions.push(TrayAction::OpenSettings);
            } else if id == self.id_quit {
                actions.push(TrayAction::Quit);
            } else if let Some(idx) = self.recent_ids.iter().position(|rid| *rid == id) {
                actions.push(TrayAction::SelectRecentProject(idx));
            }
        }
        actions
    }

    pub fn sync_state(&self, config: &Config, has_backup: bool) {
        self.toggle_item.set_text(if config.enabled {
            "Pause Image Optimize"
        } else {
            "Resume Image Optimize"
        });
        self.text_toggle_item
            .set_checked(config.text_to_file_enabled);
        self.restore_item.set_enabled(has_backup);
        self.fmt_webp_item
            .set_checked(config.format == OutputFormat::WebP);
        self.fmt_jpeg_item
            .set_checked(config.format == OutputFormat::Jpeg);
        self.fmt_png_item
            .set_checked(config.format == OutputFormat::Png);
        sync_recent_menu_items(&self.recent_items, config);

        if let Ok(icon) = generate_tray_icon(config.enabled || config.text_to_file_enabled) {
            let _ = self.tray_icon.set_icon(Some(icon));
        }
        let tooltip = if config.enabled {
            format!("Clip ({})", config.format.label())
        } else if config.text_to_file_enabled {
            "Clip (Text -> @file)".to_string()
        } else {
            "Clip (Paused)".to_string()
        };
        let _ = self.tray_icon.set_tooltip(Some(tooltip));
    }
}
