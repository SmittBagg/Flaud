// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
// Import System so we can collect information about the computer.
use sysinfo::System;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        // Register the rust command that our svelte frontend can call
        .invoke_handler(tauri::generate_handler![greet, get_cpu_usage])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// Tauri command: allows Svelte to request CPU usage.
#[tauri::command]
fn get_cpu_usage() -> Result<f32, String> {

    // Try to create a System instance.
    // If it fails, convert the error into a String and return it.
    let mut sys = System::new().map_err(|error| error.to_string())?;

    // Take an initial CPU reading.
    sys.refresh_cpu_usage();

    // Wait 500 milliseconds so CPU usage can be measured.
    std::thread::sleep(std::time::Duration::from_millis(500));

    // Take another reading.
    sys.refresh_cpu_usage();

    // Return the average CPU usage across all cores.
    Ok(sys.global_cpu_usage())
}
