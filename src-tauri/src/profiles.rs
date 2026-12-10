use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::Utc;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::db::{AppDb, export_db_snapshot, open_profile_db, restore_db_snapshot};
use crate::models::{
    CreateProfileInput, ProfileEntry, ProfilesRegistry, ProfilesStateResponse, UpdateProfileInput,
};

const DEFAULT_PROFILE_ID: &str = "default";
const DEFAULT_DB_FOLDER: &str = "superfarmledger_surreal.db";
const PROFILES_FILE: &str = "profiles.json";

struct ProfileManagerInner {
    registry: ProfilesRegistry,
    open_dbs: HashMap<String, AppDb>,
}

/// Manages isolated ledger save profiles, each backed by its own SurrealKV database directory.
pub struct ProfileManager {
    app_data_dir: PathBuf,
    inner: RwLock<ProfileManagerInner>,
}

impl ProfileManager {
    /// Initializes `ProfileManager`, migrating single-DB installs seamlessly into a `Default` profile
    /// and opening the currently active profile's SurrealKV database.
    pub async fn init(app_data_dir: PathBuf) -> Result<Self, String> {
        std::fs::create_dir_all(&app_data_dir)
            .map_err(|e| format!("Failed to create app data directory: {}", e))?;

        let mut registry = Self::load_or_init_registry(&app_data_dir)?;

        // Clean up any folders queued from earlier profile deletions before opening databases.
        let mut remaining_pending = Vec::new();
        for folder in registry.pending_delete_folders.drain(..) {
            let target = app_data_dir.join(&folder);
            if target.exists() && std::fs::remove_dir_all(&target).is_err() {
                remaining_pending.push(folder);
            }
        }
        registry.pending_delete_folders = remaining_pending;

        // Ensure active_profile_id points to an existing profile entry.
        if !registry
            .profiles
            .iter()
            .any(|p| p.id == registry.active_profile_id)
        {
            if let Some(first) = registry.profiles.first() {
                registry.active_profile_id = first.id.clone();
            }
        }

        let active_entry = registry
            .profiles
            .iter()
            .find(|p| p.id == registry.active_profile_id)
            .cloned()
            .ok_or_else(|| "No profiles available in registry".to_string())?;

        let db = Self::open_entry_db(&app_data_dir, &active_entry).await?;
        let mut open_dbs = HashMap::new();
        open_dbs.insert(active_entry.id.clone(), db);

        Self::save_registry(&app_data_dir, &registry)?;

        Ok(Self {
            app_data_dir,
            inner: RwLock::new(ProfileManagerInner { registry, open_dbs }),
        })
    }

    fn registry_path(app_data_dir: &Path) -> PathBuf {
        app_data_dir.join(PROFILES_FILE)
    }

    fn load_or_init_registry(app_data_dir: &Path) -> Result<ProfilesRegistry, String> {
        let path = Self::registry_path(app_data_dir);
        if path.exists() {
            let raw = std::fs::read_to_string(&path)
                .map_err(|e| format!("Failed to read profiles registry: {}", e))?;
            let parsed: ProfilesRegistry = serde_json::from_str(&raw)
                .map_err(|e| format!("Failed to parse profiles registry: {}", e))?;
            if !parsed.profiles.is_empty() {
                return Ok(parsed);
            }
        }

        let now = Utc::now().to_rfc3339();
        let default_entry = ProfileEntry {
            id: DEFAULT_PROFILE_ID.to_string(),
            name: "Default".to_string(),
            notes: None,
            db_folder: DEFAULT_DB_FOLDER.to_string(),
            created_at: now.clone(),
            last_used_at: now,
        };

        let registry = ProfilesRegistry {
            active_profile_id: DEFAULT_PROFILE_ID.to_string(),
            profiles: vec![default_entry],
            pending_delete_folders: Vec::new(),
        };
        Self::save_registry(app_data_dir, &registry)?;
        Ok(registry)
    }

    fn save_registry(app_data_dir: &Path, registry: &ProfilesRegistry) -> Result<(), String> {
        let path = Self::registry_path(app_data_dir);
        let serialized = serde_json::to_string_pretty(registry)
            .map_err(|e| format!("Failed to serialize profiles registry: {}", e))?;
        std::fs::write(&path, serialized)
            .map_err(|e| format!("Failed to write profiles registry: {}", e))
    }

    async fn open_entry_db(app_data_dir: &Path, entry: &ProfileEntry) -> Result<AppDb, String> {
        let db_path = app_data_dir.join(&entry.db_folder);
        let is_default = entry.id == DEFAULT_PROFILE_ID;
        let legacy_dir = if is_default { Some(app_data_dir) } else { None };
        open_profile_db(&db_path, legacy_dir, is_default).await
    }

    fn snapshot_response(registry: &ProfilesRegistry) -> ProfilesStateResponse {
        ProfilesStateResponse {
            active_profile_id: registry.active_profile_id.clone(),
            profiles: registry.profiles.clone(),
        }
    }

    /// Returns a cloned handle to the active profile's SurrealDB database.
    pub async fn active_db(&self) -> Result<AppDb, String> {
        let guard = self.inner.read().await;
        let active_id = &guard.registry.active_profile_id;
        guard
            .open_dbs
            .get(active_id)
            .cloned()
            .ok_or_else(|| "Active profile database is not open".to_string())
    }

    /// Returns the filesystem directory path of the currently active profile's database.
    pub async fn active_db_dir(&self) -> Result<PathBuf, String> {
        let guard = self.inner.read().await;
        let active_id = &guard.registry.active_profile_id;
        let entry = guard
            .registry
            .profiles
            .iter()
            .find(|p| &p.id == active_id)
            .ok_or_else(|| "Active profile not found".to_string())?;
        Ok(self.app_data_dir.join(&entry.db_folder))
    }

    pub async fn list_profiles(&self) -> ProfilesStateResponse {
        let guard = self.inner.read().await;
        Self::snapshot_response(&guard.registry)
    }

    pub async fn create_profile(
        &self,
        input: CreateProfileInput,
    ) -> Result<ProfilesStateResponse, String> {
        let trimmed_name = input.name.trim().to_string();
        if trimmed_name.is_empty() {
            return Err("Profile name is required".to_string());
        }
        if input.mode != "blank" && input.mode != "clone_current" {
            return Err("Invalid profile creation mode (must be blank or clone_current)".to_string());
        }

        let notes = input
            .notes
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty());

        let mut guard = self.inner.write().await;

        if guard
            .registry
            .profiles
            .iter()
            .any(|p| p.name.eq_ignore_ascii_case(&trimmed_name))
        {
            return Err(format!("Profile '{}' already exists", trimmed_name));
        }

        // Capture current profile snapshot before opening/creating the new database when cloning.
        let clone_snapshot = if input.mode == "clone_current" {
            let current_db = guard
                .open_dbs
                .get(&guard.registry.active_profile_id)
                .cloned()
                .ok_or_else(|| "Active profile database is not open".to_string())?;
            Some(export_db_snapshot(&current_db).await?)
        } else {
            None
        };

        let short_id = Uuid::new_v4().simple().to_string();
        let profile_id = format!("p_{}", &short_id[..12]);
        let db_folder = format!("profiles/{}/db", profile_id);
        let now = Utc::now().to_rfc3339();

        let new_entry = ProfileEntry {
            id: profile_id.clone(),
            name: trimmed_name,
            notes,
            db_folder,
            created_at: now.clone(),
            last_used_at: now,
        };

        let new_db = Self::open_entry_db(&self.app_data_dir, &new_entry).await?;
        if let Some(snapshot) = clone_snapshot {
            restore_db_snapshot(&new_db, snapshot).await?;
        }

        guard.open_dbs.insert(profile_id.clone(), new_db);
        guard.registry.profiles.push(new_entry);
        guard.registry.active_profile_id = profile_id;
        Self::save_registry(&self.app_data_dir, &guard.registry)?;

        Ok(Self::snapshot_response(&guard.registry))
    }

    pub async fn switch_profile(&self, profile_id: String) -> Result<ProfilesStateResponse, String> {
        let mut guard = self.inner.write().await;

        if guard.registry.active_profile_id == profile_id {
            return Ok(Self::snapshot_response(&guard.registry));
        }

        let target_entry = guard
            .registry
            .profiles
            .iter()
            .find(|p| p.id == profile_id)
            .cloned()
            .ok_or_else(|| format!("Profile '{}' not found", profile_id))?;

        if !guard.open_dbs.contains_key(&profile_id) {
            let db = Self::open_entry_db(&self.app_data_dir, &target_entry).await?;
            guard.open_dbs.insert(profile_id.clone(), db);
        }

        let now = Utc::now().to_rfc3339();
        if let Some(entry) = guard
            .registry
            .profiles
            .iter_mut()
            .find(|p| p.id == profile_id)
        {
            entry.last_used_at = now;
        }
        guard.registry.active_profile_id = profile_id;
        Self::save_registry(&self.app_data_dir, &guard.registry)?;

        Ok(Self::snapshot_response(&guard.registry))
    }

    pub async fn update_profile(
        &self,
        input: UpdateProfileInput,
    ) -> Result<ProfilesStateResponse, String> {
        let trimmed_name = input.name.trim().to_string();
        if trimmed_name.is_empty() {
            return Err("Profile name is required".to_string());
        }
        let notes = input
            .notes
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty());

        let mut guard = self.inner.write().await;

        if guard
            .registry
            .profiles
            .iter()
            .any(|p| p.id != input.id && p.name.eq_ignore_ascii_case(&trimmed_name))
        {
            return Err(format!("Profile '{}' already exists", trimmed_name));
        }

        let entry = guard
            .registry
            .profiles
            .iter_mut()
            .find(|p| p.id == input.id)
            .ok_or_else(|| format!("Profile '{}' not found", input.id))?;

        entry.name = trimmed_name;
        entry.notes = notes;
        Self::save_registry(&self.app_data_dir, &guard.registry)?;

        Ok(Self::snapshot_response(&guard.registry))
    }

    pub async fn delete_profile(&self, profile_id: String) -> Result<ProfilesStateResponse, String> {
        let mut guard = self.inner.write().await;

        if guard.registry.profiles.len() <= 1 {
            return Err("Cannot delete the last remaining profile".to_string());
        }
        if guard.registry.active_profile_id == profile_id {
            return Err("Switch to another profile before deleting the active profile".to_string());
        }

        let idx = guard
            .registry
            .profiles
            .iter()
            .position(|p| p.id == profile_id)
            .ok_or_else(|| format!("Profile '{}' not found", profile_id))?;

        let removed = guard.registry.profiles.remove(idx);

        // Drop any cached SurrealDB handle before removing its folder from disk.
        guard.open_dbs.remove(&profile_id);

        let folder_to_remove = if removed.db_folder == DEFAULT_DB_FOLDER {
            removed.db_folder.clone()
        } else {
            // Remove the profile's parent folder `profiles/<id>` (includes any .bak copies).
            Path::new(&removed.db_folder)
                .parent()
                .and_then(|p| p.to_str())
                .unwrap_or(&removed.db_folder)
                .to_string()
        };

        let target_path = self.app_data_dir.join(&folder_to_remove);
        if target_path.exists() {
            let mut deleted = false;
            for _ in 0..5 {
                if std::fs::remove_dir_all(&target_path).is_ok() {
                    deleted = true;
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(30)).await;
            }
            if !deleted {
                guard.registry.pending_delete_folders.push(folder_to_remove);
            }
        }

        Self::save_registry(&self.app_data_dir, &guard.registry)?;
        Ok(Self::snapshot_response(&guard.registry))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Account;

    #[tokio::test]
    async fn test_profile_isolation_clone_switch_rename_and_delete() {
        let temp_dir =
            std::env::temp_dir().join(format!("test_profiles_{}", Uuid::new_v4().simple()));
        let manager = ProfileManager::init(temp_dir.clone())
            .await
            .expect("Failed to init ProfileManager");

        // 1. Default profile initializes with 1 starter account.
        let initial = manager.list_profiles().await;
        assert_eq!(initial.active_profile_id, "default");
        assert_eq!(initial.profiles.len(), 1);

        let default_db = manager.active_db().await.expect("active db");
        let default_accounts: Vec<Account> = default_db.select("account").await.unwrap();
        assert_eq!(default_accounts.len(), 1);

        // 2. Create a blank profile: must have 0 accounts and become active.
        let after_blank = manager
            .create_profile(CreateProfileInput {
                name: "Server B".to_string(),
                notes: Some("Clean server farm".to_string()),
                mode: "blank".to_string(),
            })
            .await
            .expect("create blank profile");

        assert_eq!(after_blank.profiles.len(), 2);
        let server_b_id = after_blank.active_profile_id.clone();
        assert_ne!(server_b_id, "default");

        let server_b_db = manager.active_db().await.expect("server b db");
        let server_b_accounts: Vec<Account> = server_b_db.select("account").await.unwrap();
        assert_eq!(server_b_accounts.len(), 0);

        // Add two accounts in Server B and verify Default stays untouched at 1.
        let now = Utc::now().to_rfc3339();
        for name in ["ServerB-Bot1", "ServerB-Bot2"] {
            let _: Option<Account> = server_b_db
                .create("account")
                .content(serde_json::json!({
                    "name": name,
                    "notes": "Isolated bot",
                    "category": "active",
                    "active": true,
                    "created_at": now,
                    "updated_at": now,
                }))
                .await
                .unwrap();
        }

        // 3. Clone Server B into a third profile.
        let after_clone = manager
            .create_profile(CreateProfileInput {
                name: "Server B Copy".to_string(),
                notes: None,
                mode: "clone_current".to_string(),
            })
            .await
            .expect("clone profile");
        let clone_id = after_clone.active_profile_id.clone();
        let clone_db = manager.active_db().await.unwrap();
        let clone_accounts: Vec<Account> = clone_db.select("account").await.unwrap();
        assert_eq!(clone_accounts.len(), 2);

        // 4. Switch rapidly back to default and confirm original 1 account is intact.
        manager
            .switch_profile("default".to_string())
            .await
            .expect("switch to default");
        let back_default_db = manager.active_db().await.unwrap();
        let back_default_accounts: Vec<Account> = back_default_db.select("account").await.unwrap();
        assert_eq!(back_default_accounts.len(), 1);
        assert_eq!(back_default_accounts[0].name, "Bot-01 (Main)");

        // 5. Rename default profile.
        let renamed = manager
            .update_profile(UpdateProfileInput {
                id: "default".to_string(),
                name: "Main Farm".to_string(),
                notes: Some("Primary ledger".to_string()),
            })
            .await
            .expect("rename profile");
        assert_eq!(renamed.profiles[0].name, "Main Farm");

        // 6. Active profile cannot be deleted, while inactive profiles can be deleted cleanly.
        let err_delete_active = manager.delete_profile("default".to_string()).await;
        assert!(err_delete_active.is_err());

        let after_delete = manager
            .delete_profile(clone_id)
            .await
            .expect("delete inactive profile");
        assert_eq!(after_delete.profiles.len(), 2);

        // Clean up temp test directory.
        drop(manager);
        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
