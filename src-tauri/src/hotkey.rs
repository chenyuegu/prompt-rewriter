//! 全局快捷键：注册给定的加速键，触发时写标准错误。

use std::str::FromStr;

use tauri::AppHandle;
use tauri_plugin_global_shortcut::{
    Error, GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState,
};

pub const DEFAULT_ACCELERATOR: &str = "Ctrl+Alt+E";

pub fn register(app: &AppHandle, accelerator: &str) {
    let registration = Shortcut::from_str(accelerator)
        .map_err(|error| Error::GlobalHotkey(error.to_string()))
        .and_then(|shortcut| app.global_shortcut().register(shortcut));
    match registration {
        Ok(()) => eprintln!("[hotkey] registered {accelerator}"),
        Err(error) => eprintln!("[hotkey] register failed {accelerator}: {error}"),
    }
}

pub fn on_shortcut_event(_app: &AppHandle, shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state == ShortcutState::Pressed {
        eprintln!("[hotkey] triggered {shortcut}");
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};

    use super::DEFAULT_ACCELERATOR;

    // 默认加速键必须能解析，否则注册不上
    #[test]
    fn default_accelerator_parses() {
        let shortcut = Shortcut::from_str(DEFAULT_ACCELERATOR).expect("默认加速键应能解析");

        assert_eq!(
            shortcut,
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyE)
        );
    }
}
