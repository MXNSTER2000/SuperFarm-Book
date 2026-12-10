pub mod commands;
pub mod db;
pub mod models;
pub mod profiles;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("./data"));

            let profile_manager =
                tauri::async_runtime::block_on(profiles::ProfileManager::init(app_data_dir.clone()))?;
            app.manage(db::AppDataDir(app_data_dir));
            app.manage(profile_manager);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_games,
            commands::switch_game,
            commands::create_game,
            commands::update_game,
            commands::delete_game,
            commands::get_profiles,
            commands::create_profile,
            commands::switch_profile,
            commands::update_profile,
            commands::delete_profile,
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
