use serde::Serialize;

#[derive(Serialize)]
struct RuntimeStatus {
    product: &'static str,
    version: &'static str,
    shell: &'static str,
    protection: &'static str,
    note: &'static str,
}

#[tauri::command]
fn get_runtime_status() -> RuntimeStatus {
    RuntimeStatus {
        product: "BOROSEC AI NANO",
        version: env!("CARGO_PKG_VERSION"),
        shell: "tauri_2",
        protection: "development",
        note: "Native desktop shell connected. Endpoint protection remains in development.",
    }
}

#[tauri::command]
fn get_telemetry_snapshot() -> borosec_agent::telemetry::TelemetrySnapshot {
    borosec_agent::telemetry::snapshot()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_runtime_status, get_telemetry_snapshot])
        .run(tauri::generate_context!())
        .expect("error while running BOROSEC AI NANO");
}
