//! 应用装配：全局快捷键插件、托盘、设置窗口的关闭语义。

mod hotkey;
mod tray;

use tauri::WindowEvent;

pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(hotkey::on_shortcut_event)
                .build(),
        )
        .setup(|app| {
            tray::create(app.handle())?;
            hotkey::register(app.handle(), hotkey::DEFAULT_ACCELERATOR);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("Prompt Rewriter 启动失败");
}
