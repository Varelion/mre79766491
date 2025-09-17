/*!SECTION
*
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    mre79766491_lib::run()
}
*/

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;

fn main() {
    mre79766491_lib::run();
    tauri::Builder::default()
        .setup(|app: &mut tauri::App| {
            #[cfg(debug_assertions)]
            {
                let window = app.get_webview_window("main").unwrap();

                // Spawn async task to delay opening devtools slightly
                tauri::async_runtime::spawn(async move {
                    // small delay to ensure window is ready
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    window.open_devtools();
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
