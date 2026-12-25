// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
// Import System so we can collect information about the computer.
use sysinfo::System;
use serde::{Deserialize, Serialize};

// Holds the GPU information that Rust sends to Svelte.
#[derive(Serialize)]
struct GpuInfo {
    name: String,
    utilization: f32,
    temperature: f32,
    memory_used: u64,
    memory_total: u64,
    power_draw: f32,
    fan_speed: Option<u32>,
}

// Holds system memory information sent from Rust to Svelte.
#[derive(Serialize)]
struct RamInfo {
    total_memory: u64,
    used_memory: u64,
    available_memory: u64,
    utilization: f32,
}

// Represents the message Ollama returns to us.
#[derive(Deserialize)]
struct OllamaMessage {
    content: String,
}

// Represents the overall response from Ollama's chat API.
#[derive(Deserialize)]
struct OllamaChatResponse {
    message: OllamaMessage,
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        // Register the rust command that our svelte frontend can call
        .invoke_handler(tauri::generate_handler![
            greet, 
            get_cpu_usage,
            get_gpu_info,
            get_ram_info,
            chat_with_ollama
            ])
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

// Tauri command: retrieves GPU statistics using NVIDIA's nvidia-smi tool.
#[tauri::command]
fn get_gpu_info() -> Result<GpuInfo, String> {
    // Run nvidia-smi and request the GPU metrics as CSV.
    let output = std::process::Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,utilization.gpu,temperature.gpu,memory.used,memory.total,power.draw,fan.speed",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .map_err(|error| format!("Failed to run nvidia-smi: {error}"))?;

    // Check whether nvidia-smi completed successfully.
    if !output.status.success() {
        return Err("nvidia-smi returned an error".to_string());
    }

    // Convert the command output from bytes into readable text.
    let output_text = String::from_utf8(output.stdout)
        .map_err(|error| format!("Invalid command output: {error}"))?;

    // Split the CSV output into individual fields.
    let fields: Vec<&str> = output_text.trim().split(',').map(str::trim).collect();

    // Make sure we received all seven expected fields.
    if fields.len() != 7 {
        return Err(format!("Expected 7 GPU fields, received {}", fields.len()));
    }

    // Convert the text fields into the correct Rust data types.
    Ok(GpuInfo {
        name: fields[0].to_string(),
        utilization: fields[1].parse().map_err(|_| "Invalid GPU utilization")?,
        temperature: fields[2].parse().map_err(|_| "Invalid GPU temperature")?,
        memory_used: fields[3].parse().map_err(|_| "Invalid VRAM usage")?,
        memory_total: fields[4].parse().map_err(|_| "Invalid total VRAM")?,
        power_draw: fields[5].parse().map_err(|_| "Invalid power reading")?,
        fan_speed: fields[6].parse().ok(),
    })
}

// Tauri command: retrieves system RAM information.
#[tauri::command]
fn get_ram_info() -> Result<RamInfo, String> {
    // Initialize sysinfo so we can read system memory.
    let mut sys = System::new()
        .map_err(|error| format!("Failed to initialize system: {error}"))?;

    // Refresh memory information to get current readings.
    sys.refresh_memory();

    // Collect total and used physical RAM (values are in bytes).
    let total = sys.total_memory();
    let used = sys.used_memory();
    let available = sys.available_memory();

    // Calculate the percentage of RAM currently being used.
    let utilization = if total > 0 {
        (used as f32 / total as f32) * 100.0
    } else {
        0.0
    };

    // Package the readings into our RAM data structure.
    Ok(RamInfo {
        total_memory: total,
        used_memory: used,
        available_memory: available,
        utilization,
    })
}

// Sends a message to our local Qwen model through Ollama.
#[tauri::command]
async fn chat_with_ollama(message: String) -> Result<String, String> {

    // Create an HTTP client to communicate with Ollama.
    let client = reqwest::Client::new();

    // Send the user's message to Ollama's chat endpoint.
    let response = client
        .post("http://localhost:11434/api/chat")
        .json(&serde_json::json!({
            "model": "qwen3:8b",
            "messages": [
                {
                    "role": "user",
                    "content": message
                }
            ],
            "stream": false
        }))
        .send()
        .await
        .map_err(|error| format!("Failed to connect to Ollama: {error}"))?;

    // Check whether Ollama returned a successful HTTP response.
    let response = response
        .error_for_status()
        .map_err(|error| format!("Ollama returned an error: {error}"))?;

    // Convert Ollama's JSON response into our Rust structure.
    let chat_response = response
        .json::<OllamaChatResponse>()
        .await
        .map_err(|error| format!("Failed to read Ollama response: {error}"))?;

    // Return Qwen's generated text to the frontend.
    Ok(chat_response.message.content)
}
