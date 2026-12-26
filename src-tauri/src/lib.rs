use synaptic_app::App;
use synaptic_backend_apt::AptBackend;
use synaptic_core::PackageSummary;
use tauri::State;

#[tauri::command]
fn list_packages(app: State<'_, App>) -> Result<Vec<PackageSummary>, String> {
    app.list_packages().map_err(|err| err.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let backend = AptBackend::open().expect("start apt backend");
    let app = App::new(Box::new(backend));
    tauri::Builder::default()
        .manage(app)
        .invoke_handler(tauri::generate_handler![list_packages])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
