// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod commands;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn test(funky_adder: Vec<u8>) -> u16 {
    // Sum all the elements, converting u8 to u16 to avoid overflow
    let sum: u16 = funky_adder.iter().map(|&x| x as u16).sum();
    return sum;
}

// New function that returns a configured builder instead of running immediately
pub fn create_app() -> tauri::Builder<tauri::Wry> {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            test,
            commands::my_custom_command
        ]) 
}

// Keep the original run() function for backward compatibility
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    create_app()
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
