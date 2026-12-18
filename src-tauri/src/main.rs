// Sembunyikan jendela konsol tambahan di Windows pada build rilis.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        // Dialog "Simpan sebagai" dan penulisan file untuk Ekspor Excel, CSV, dan Simpan proyek (.json)
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .run(tauri::generate_context!())
        .expect("gagal menjalankan SCOPE");
}
