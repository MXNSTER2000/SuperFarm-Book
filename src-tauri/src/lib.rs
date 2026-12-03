pub mod commands;
pub mod db;
pub mod models;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("./data"));

            let db = tauri::async_runtime::block_on(db::init_db(app_data_dir.clone()))?;
            app.manage(db::AppDataDir(app_data_dir));
            app.manage(db);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_summary,
            commands::get_accounts,
            commands::create_account,
            commands::update_account,
            commands::update_account_category,
            commands::delete_account,
            commands::repair_corrupted_accounts,
            commands::export_backup_json,
            commands::import_backup_json,
            commands::get_income_list,
            commands::create_income,
            commands::update_income,
            commands::delete_income,
            commands::get_expenses_list,
            commands::create_expense,
            commands::update_expense,
            commands::delete_expense,
            commands::get_buffs,
            commands::create_buff,
            commands::update_buff,
            commands::delete_buff,
            commands::get_subscriptions,
            commands::create_subscription,
            commands::delete_subscription,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
