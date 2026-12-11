use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::Utc;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::db::{AppDb, export_db_snapshot, open_profile_db_with_defaults, restore_db_snapshot};
use crate::models::{
    CreateGameInput, CreateProfileInput, FactionCurrency, GameEntry, GamesRegistry,
    GamesStateResponse, ProfileEntry, ProfilesRegistry, ProfilesStateResponse, SwitchGameResponse,
    UpdateGameInput, UpdateProfileInput,
};

const DEFAULT_GAME_ID: &str = "dsr";
const DEFAULT_PROFILE_ID: &str = "default";
const DEFAULT_DB_FOLDER: &str = "superfarmledger_surreal.db";
const PROFILES_FILE: &str = "profiles.json";
const GAMES_FILE: &str = "games.json";

struct ProfileManagerInner {
    games_registry: GamesRegistry,
    registry: ProfilesRegistry,
    open_dbs: HashMap<String, AppDb>,
}

/// Manages game configurations and isolated per-game ledger save profiles.
pub struct ProfileManager {
    app_data_dir: PathBuf,
    inner: RwLock<ProfileManagerInner>,
}

fn builtin_games() -> Vec<GameEntry> {
    let now = Utc::now().to_rfc3339();
    vec![
        GameEntry {
            id: "dsr".to_string(),
            name: "Digimon Super Rumble".to_string(),
            code: "DSR · Bits".to_string(),
            initial: "D".to_string(),
            currency_name: "Bits".to_string(),
            available_currencies: vec!["Bits".to_string()],
            factions: Vec::new(),
            unit_label: "M".to_string(),
            unit_divisor: 1_000_000.0,
            rate_unit_label: "1M".to_string(),
            default_rate: 15_000.0,
            is_builtin: true,
            created_at: now.clone(),
        },
        GameEntry {
            id: "rf".to_string(),
            name: "RF Online".to_string(),
            code: "RF · Race/CC".to_string(),
            initial: "R".to_string(),
            currency_name: "Disena".to_string(),
            available_currencies: vec![
                "Disena".to_string(),
                "Dalant".to_string(),
                "CP".to_string(),
                "CC".to_string(),
            ],
            factions: vec![
                FactionCurrency {
                    name: "Bellato".to_string(),
                    currency: "Dalant".to_string(),
                },
                FactionCurrency {
                    name: "Cora".to_string(),
                    currency: "Disena".to_string(),
                },
                FactionCurrency {
                    name: "Accretia".to_string(),
                    currency: "CP".to_string(),
                },
            ],
            unit_label: "M".to_string(),
            unit_divisor: 1_000_000.0,
            rate_unit_label: "1M".to_string(),
            default_rate: 5_000.0,
            is_builtin: true,
            created_at: now,
        },
    ]
}

fn normalize_currencies(primary: &str, raw: Vec<String>) -> Vec<String> {
    let mut result = Vec::new();
    let trimmed_primary = primary.trim();
    if !trimmed_primary.is_empty() {
        result.push(trimmed_primary.to_string());
    }
    for item in raw {
        let t = item.trim();
        if !t.is_empty() && !result.iter().any(|existing| existing.eq_ignore_ascii_case(t)) {
            result.push(t.to_string());
        }
    }
    if result.is_empty() {
        result.push("Gold".to_string());
    }
    result
}

fn compute_initial(name: &str) -> String {
    name.trim()
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "G".to_string())
}

impl ProfileManager {
    /// Initializes `ProfileManager`, loading games & profiles registries and opening the active profile DB.
    pub async fn init(app_data_dir: PathBuf) -> Result<Self, String> {
        std::fs::create_dir_all(&app_data_dir)
            .map_err(|e| format!("Failed to create app data directory: {}", e))?;

        let mut games_registry = Self::load_or_init_games_registry(&app_data_dir)?;
        let mut registry = Self::load_or_init_profiles_registry(&app_data_dir)?;

        // Clean up any folders queued from earlier deletions before opening databases.
        let mut remaining_pending = Vec::new();
        for folder in registry.pending_delete_folders.drain(..) {
            let target = app_data_dir.join(&folder);
            if target.exists() && std::fs::remove_dir_all(&target).is_err() {
                remaining_pending.push(folder);
            }
        }
        registry.pending_delete_folders = remaining_pending;

        // Ensure active_game_id points to a valid game entry.
        if !games_registry
            .games
            .iter()
            .any(|g| g.id == games_registry.active_game_id)
        {
            if let Some(first_game) = games_registry.games.first() {
                games_registry.active_game_id = first_game.id.clone();
            }
        }

        // Ensure active_profile_id points to an existing profile belonging to active_game_id.
        let active_game_id = games_registry.active_game_id.clone();
        let active_valid = registry
            .profiles
            .iter()
            .any(|p| p.id == registry.active_profile_id && p.game_id == active_game_id);

        if !active_valid {
            if let Some(found) = registry
                .profiles
                .iter()
                .find(|p| p.game_id == active_game_id)
            {
                registry.active_profile_id = found.id.clone();
            } else if let Some(first) = registry.profiles.first() {
                games_registry.active_game_id = first.game_id.clone();
                registry.active_profile_id = first.id.clone();
            }
        }

        let active_game = games_registry
            .games
            .iter()
            .find(|g| g.id == games_registry.active_game_id)
            .cloned()
            .ok_or_else(|| "No games available in registry".to_string())?;

        let active_entry = registry
            .profiles
            .iter()
            .find(|p| p.id == registry.active_profile_id)
            .cloned()
            .ok_or_else(|| "No profiles available in registry".to_string())?;

        registry
            .last_profile_by_game
            .insert(active_game.id.clone(), active_entry.id.clone());

        let db = Self::open_entry_db(&app_data_dir, &active_entry, &active_game).await?;
        let mut open_dbs = HashMap::new();
        open_dbs.insert(active_entry.id.clone(), db);

        Self::save_games_registry(&app_data_dir, &games_registry)?;
        Self::save_profiles_registry(&app_data_dir, &registry)?;

        Ok(Self {
            app_data_dir,
            inner: RwLock::new(ProfileManagerInner {
                games_registry,
                registry,
                open_dbs,
            }),
        })
    }

    fn games_registry_path(app_data_dir: &Path) -> PathBuf {
        app_data_dir.join(GAMES_FILE)
    }

    fn profiles_registry_path(app_data_dir: &Path) -> PathBuf {
        app_data_dir.join(PROFILES_FILE)
    }

    fn load_or_init_games_registry(app_data_dir: &Path) -> Result<GamesRegistry, String> {
        let path = Self::games_registry_path(app_data_dir);
        if path.exists() {
            let raw = std::fs::read_to_string(&path)
                .map_err(|e| format!("Failed to read games registry: {}", e))?;
            let mut parsed: GamesRegistry = serde_json::from_str(&raw)
                .map_err(|e| format!("Failed to parse games registry: {}", e))?;
            // Ensure built-in presets exist even if upgrading from an older list.
            for builtin in builtin_games() {
                if !parsed.games.iter().any(|g| g.id == builtin.id) {
                    parsed.games.push(builtin);
                }
            }
            // Migrate initial RF preset currency "Gold" -> "CC" if unchanged from old default.
            if let Some(rf) = parsed.games.iter_mut().find(|g| g.id == "rf") {
                if rf.code == "RF · Race/Gold" {
                    rf.code = "RF · Race/CC".to_string();
                }
                for cur in &mut rf.available_currencies {
                    if cur == "Gold" {
                        *cur = "CC".to_string();
                    }
                }
                if rf.currency_name == "Gold" {
                    rf.currency_name = "CC".to_string();
                }
            }
            if !parsed.games.is_empty() {
                return Ok(parsed);
            }
        }

        let registry = GamesRegistry {
            active_game_id: DEFAULT_GAME_ID.to_string(),
            games: builtin_games(),
        };
        Self::save_games_registry(app_data_dir, &registry)?;
        Ok(registry)
    }

    fn load_or_init_profiles_registry(app_data_dir: &Path) -> Result<ProfilesRegistry, String> {
        let path = Self::profiles_registry_path(app_data_dir);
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
            game_id: DEFAULT_GAME_ID.to_string(),
            name: "Default".to_string(),
            notes: None,
            db_folder: DEFAULT_DB_FOLDER.to_string(),
            created_at: now.clone(),
            last_used_at: now,
        };

        let mut last_by_game = HashMap::new();
        last_by_game.insert(DEFAULT_GAME_ID.to_string(), DEFAULT_PROFILE_ID.to_string());

        let registry = ProfilesRegistry {
            active_profile_id: DEFAULT_PROFILE_ID.to_string(),
            profiles: vec![default_entry],
            last_profile_by_game: last_by_game,
            pending_delete_folders: Vec::new(),
        };
        Self::save_profiles_registry(app_data_dir, &registry)?;
        Ok(registry)
    }

    fn save_games_registry(app_data_dir: &Path, registry: &GamesRegistry) -> Result<(), String> {
        let path = Self::games_registry_path(app_data_dir);
        let serialized = serde_json::to_string_pretty(registry)
            .map_err(|e| format!("Failed to serialize games registry: {}", e))?;
        std::fs::write(&path, serialized)
            .map_err(|e| format!("Failed to write games registry: {}", e))
    }

    fn save_profiles_registry(
        app_data_dir: &Path,
        registry: &ProfilesRegistry,
    ) -> Result<(), String> {
        let path = Self::profiles_registry_path(app_data_dir);
        let serialized = serde_json::to_string_pretty(registry)
            .map_err(|e| format!("Failed to serialize profiles registry: {}", e))?;
        std::fs::write(&path, serialized)
            .map_err(|e| format!("Failed to write profiles registry: {}", e))
    }

    async fn open_entry_db(
        app_data_dir: &Path,
        entry: &ProfileEntry,
        game: &GameEntry,
    ) -> Result<AppDb, String> {
        let db_path = app_data_dir.join(&entry.db_folder);
        let is_legacy_default = entry.id == DEFAULT_PROFILE_ID;
        let legacy_dir = if is_legacy_default {
            Some(app_data_dir)
        } else {
            None
        };
        let default_farm_name = format!("{} ({})", game.name, entry.name);
        open_profile_db_with_defaults(
            &db_path,
            legacy_dir,
            is_legacy_default,
            &default_farm_name,
            game.default_rate,
        )
        .await
    }

    fn snapshot_games(games_registry: &GamesRegistry) -> GamesStateResponse {
        GamesStateResponse {
            active_game_id: games_registry.active_game_id.clone(),
            games: games_registry.games.clone(),
        }
    }

    fn snapshot_profiles(
        games_registry: &GamesRegistry,
        registry: &ProfilesRegistry,
    ) -> ProfilesStateResponse {
        ProfilesStateResponse {
            active_game_id: games_registry.active_game_id.clone(),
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

    /// Returns the currently active `GameEntry`.
    pub async fn active_game(&self) -> Result<GameEntry, String> {
        let guard = self.inner.read().await;
        let game_id = &guard.games_registry.active_game_id;
        guard
            .games_registry
            .games
            .iter()
            .find(|g| &g.id == game_id)
            .cloned()
            .ok_or_else(|| "Active game not found".to_string())
    }

    pub async fn list_games(&self) -> GamesStateResponse {
        let guard = self.inner.read().await;
        Self::snapshot_games(&guard.games_registry)
    }

    pub async fn list_profiles(&self) -> ProfilesStateResponse {
        let guard = self.inner.read().await;
        Self::snapshot_profiles(&guard.games_registry, &guard.registry)
    }

    pub async fn switch_game(&self, game_id: String) -> Result<SwitchGameResponse, String> {
        let mut guard = self.inner.write().await;

        let target_game = guard
            .games_registry
            .games
            .iter()
            .find(|g| g.id == game_id)
            .cloned()
            .ok_or_else(|| format!("Game '{}' not found", game_id))?;

        let preferred_profile_id = guard.registry.last_profile_by_game.get(&game_id).cloned();

        let existing_profile = preferred_profile_id
            .and_then(|pid| {
                guard
                    .registry
                    .profiles
                    .iter()
                    .find(|p| p.id == pid && p.game_id == game_id)
                    .cloned()
            })
            .or_else(|| {
                guard
                    .registry
                    .profiles
                    .iter()
                    .find(|p| p.game_id == game_id)
                    .cloned()
            });

        let target_profile = if let Some(entry) = existing_profile {
            entry
        } else {
            // First time switching into this game: create a clean Default profile for it.
            let short_id = Uuid::new_v4().simple().to_string();
            let profile_id = format!("p_{}", &short_id[..12]);
            let db_folder = format!("profiles/{}/db", profile_id);
            let now = Utc::now().to_rfc3339();
            let new_entry = ProfileEntry {
                id: profile_id,
                game_id: game_id.clone(),
                name: "Default".to_string(),
                notes: None,
                db_folder,
                created_at: now.clone(),
                last_used_at: now,
            };
            guard.registry.profiles.push(new_entry.clone());
            new_entry
        };

        if !guard.open_dbs.contains_key(&target_profile.id) {
            let db = Self::open_entry_db(&self.app_data_dir, &target_profile, &target_game).await?;
            guard.open_dbs.insert(target_profile.id.clone(), db);
        }

        let now = Utc::now().to_rfc3339();
        if let Some(entry) = guard
            .registry
            .profiles
            .iter_mut()
            .find(|p| p.id == target_profile.id)
        {
            entry.last_used_at = now;
        }

        guard.games_registry.active_game_id = game_id.clone();
        guard.registry.active_profile_id = target_profile.id.clone();
        guard
            .registry
            .last_profile_by_game
            .insert(game_id, target_profile.id);

        Self::save_games_registry(&self.app_data_dir, &guard.games_registry)?;
        Self::save_profiles_registry(&self.app_data_dir, &guard.registry)?;

        Ok(SwitchGameResponse {
            games: Self::snapshot_games(&guard.games_registry),
            profiles: Self::snapshot_profiles(&guard.games_registry, &guard.registry),
        })
    }

    pub async fn create_game(&self, input: CreateGameInput) -> Result<SwitchGameResponse, String> {
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err("Game name is required".to_string());
        }
        let currency_name = input.currency_name.trim().to_string();
        if currency_name.is_empty() {
            return Err("Currency name is required".to_string());
        }
        if !input.unit_divisor.is_finite() || input.unit_divisor <= 0.0 {
            return Err("Unit divisor must be greater than zero".to_string());
        }
        if !input.default_rate.is_finite() || input.default_rate < 0.0 {
            return Err("Default rate must be zero or greater".to_string());
        }

        let mut guard = self.inner.write().await;

        if guard
            .games_registry
            .games
            .iter()
            .any(|g| g.name.eq_ignore_ascii_case(&name))
        {
            return Err(format!("Game '{}' already exists", name));
        }

        let short_id = Uuid::new_v4().simple().to_string();
        let game_id = format!("g_{}", &short_id[..8]);
        let code = if input.code.trim().is_empty() {
            format!("{} · {}", compute_initial(&name), currency_name)
        } else {
            input.code.trim().to_string()
        };
        let available_currencies = normalize_currencies(&currency_name, input.available_currencies);
        let rate_unit_label = if input.rate_unit_label.trim().is_empty() {
            "1".to_string()
        } else {
            input.rate_unit_label.trim().to_string()
        };
        let now = Utc::now().to_rfc3339();

        let new_game = GameEntry {
            id: game_id.clone(),
            name: name.clone(),
            code,
            initial: compute_initial(&name),
            currency_name,
            available_currencies,
            factions: input.factions,
            unit_label: input.unit_label.trim().to_string(),
            unit_divisor: input.unit_divisor,
            rate_unit_label,
            default_rate: input.default_rate,
            is_builtin: false,
            created_at: now.clone(),
        };

        let prof_short = Uuid::new_v4().simple().to_string();
        let profile_id = format!("p_{}", &prof_short[..12]);
        let db_folder = format!("profiles/{}/db", profile_id);
        let new_profile = ProfileEntry {
            id: profile_id.clone(),
            game_id: game_id.clone(),
            name: "Default".to_string(),
            notes: None,
            db_folder,
            created_at: now.clone(),
            last_used_at: now,
        };

        let new_db = Self::open_entry_db(&self.app_data_dir, &new_profile, &new_game).await?;
        guard.open_dbs.insert(profile_id.clone(), new_db);
        guard.games_registry.games.push(new_game);
        guard.games_registry.active_game_id = game_id.clone();
        guard.registry.profiles.push(new_profile);
        guard.registry.active_profile_id = profile_id.clone();
        guard.registry.last_profile_by_game.insert(game_id, profile_id);

        Self::save_games_registry(&self.app_data_dir, &guard.games_registry)?;
        Self::save_profiles_registry(&self.app_data_dir, &guard.registry)?;

        Ok(SwitchGameResponse {
            games: Self::snapshot_games(&guard.games_registry),
            profiles: Self::snapshot_profiles(&guard.games_registry, &guard.registry),
        })
    }

    pub async fn update_game(&self, input: UpdateGameInput) -> Result<GamesStateResponse, String> {
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err("Game name is required".to_string());
        }
        let currency_name = input.currency_name.trim().to_string();
        if currency_name.is_empty() {
            return Err("Currency name is required".to_string());
        }
        if !input.unit_divisor.is_finite() || input.unit_divisor <= 0.0 {
            return Err("Unit divisor must be greater than zero".to_string());
        }
        if !input.default_rate.is_finite() || input.default_rate < 0.0 {
            return Err("Default rate must be zero or greater".to_string());
        }

        let mut guard = self.inner.write().await;

        if guard
            .games_registry
            .games
            .iter()
            .any(|g| g.id != input.id && g.name.eq_ignore_ascii_case(&name))
        {
            return Err(format!("Game '{}' already exists", name));
        }

        let game = guard
            .games_registry
            .games
            .iter_mut()
            .find(|g| g.id == input.id)
            .ok_or_else(|| format!("Game '{}' not found", input.id))?;

        game.name = name.clone();
        game.code = if input.code.trim().is_empty() {
            format!("{} · {}", compute_initial(&name), currency_name)
        } else {
            input.code.trim().to_string()
        };
        game.initial = compute_initial(&name);
        game.available_currencies = normalize_currencies(&currency_name, input.available_currencies);
        game.currency_name = currency_name;
        game.factions = input.factions;
        game.unit_label = input.unit_label.trim().to_string();
        game.unit_divisor = input.unit_divisor;
        game.rate_unit_label = if input.rate_unit_label.trim().is_empty() {
            "1".to_string()
        } else {
            input.rate_unit_label.trim().to_string()
        };
        game.default_rate = input.default_rate;

        Self::save_games_registry(&self.app_data_dir, &guard.games_registry)?;
        Ok(Self::snapshot_games(&guard.games_registry))
    }

    pub async fn delete_game(&self, game_id: String) -> Result<GamesStateResponse, String> {
        let mut guard = self.inner.write().await;

        if guard.games_registry.active_game_id == game_id {
            return Err("Switch to another game before deleting the active game".to_string());
        }

        let idx = guard
            .games_registry
            .games
            .iter()
            .position(|g| g.id == game_id)
            .ok_or_else(|| format!("Game '{}' not found", game_id))?;

        if guard.games_registry.games[idx].is_builtin {
            return Err("Built-in games cannot be deleted".to_string());
        }

        guard.games_registry.games.remove(idx);
        guard.registry.last_profile_by_game.remove(&game_id);

        // Remove all profiles & DB folders belonging to this game.
        let mut removed_profiles = Vec::new();
        guard.registry.profiles.retain(|p| {
            if p.game_id == game_id {
                removed_profiles.push(p.clone());
                false
            } else {
                true
            }
        });

        for removed in removed_profiles {
            guard.open_dbs.remove(&removed.id);
            Self::remove_profile_folder(&self.app_data_dir, &mut guard.registry, &removed).await;
        }

        Self::save_games_registry(&self.app_data_dir, &guard.games_registry)?;
        Self::save_profiles_registry(&self.app_data_dir, &guard.registry)?;
        Ok(Self::snapshot_games(&guard.games_registry))
    }

    async fn remove_profile_folder(
        app_data_dir: &Path,
        registry: &mut ProfilesRegistry,
        removed: &ProfileEntry,
    ) {
        let folder_to_remove = if removed.db_folder == DEFAULT_DB_FOLDER {
            removed.db_folder.clone()
        } else {
            Path::new(&removed.db_folder)
                .parent()
                .and_then(|p| p.to_str())
                .unwrap_or(&removed.db_folder)
                .to_string()
        };

        let target_path = app_data_dir.join(&folder_to_remove);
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
                registry.pending_delete_folders.push(folder_to_remove);
            }
        }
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
        let active_game_id = guard.games_registry.active_game_id.clone();
        let active_game = guard
            .games_registry
            .games
            .iter()
            .find(|g| g.id == active_game_id)
            .cloned()
            .ok_or_else(|| "Active game not found".to_string())?;

        if guard
            .registry
            .profiles
            .iter()
            .any(|p| p.game_id == active_game_id && p.name.eq_ignore_ascii_case(&trimmed_name))
        {
            return Err(format!("Profile '{}' already exists in this game", trimmed_name));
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
            game_id: active_game_id.clone(),
            name: trimmed_name,
            notes,
            db_folder,
            created_at: now.clone(),
            last_used_at: now,
        };

        let new_db = Self::open_entry_db(&self.app_data_dir, &new_entry, &active_game).await?;
        if let Some(snapshot) = clone_snapshot {
            restore_db_snapshot(&new_db, snapshot).await?;
        }

        guard.open_dbs.insert(profile_id.clone(), new_db);
        guard.registry.profiles.push(new_entry);
        guard.registry.active_profile_id = profile_id.clone();
        guard
            .registry
            .last_profile_by_game
            .insert(active_game_id, profile_id);
        Self::save_profiles_registry(&self.app_data_dir, &guard.registry)?;

        Ok(Self::snapshot_profiles(&guard.games_registry, &guard.registry))
    }

    pub async fn switch_profile(&self, profile_id: String) -> Result<ProfilesStateResponse, String> {
        let mut guard = self.inner.write().await;

        if guard.registry.active_profile_id == profile_id {
            return Ok(Self::snapshot_profiles(&guard.games_registry, &guard.registry));
        }

        let target_entry = guard
            .registry
            .profiles
            .iter()
            .find(|p| p.id == profile_id)
            .cloned()
            .ok_or_else(|| format!("Profile '{}' not found", profile_id))?;

        let target_game = guard
            .games_registry
            .games
            .iter()
            .find(|g| g.id == target_entry.game_id)
            .cloned()
            .ok_or_else(|| format!("Game '{}' not found", target_entry.game_id))?;

        if !guard.open_dbs.contains_key(&profile_id) {
            let db = Self::open_entry_db(&self.app_data_dir, &target_entry, &target_game).await?;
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
        guard.games_registry.active_game_id = target_entry.game_id.clone();
        guard.registry.active_profile_id = profile_id.clone();
        guard
            .registry
            .last_profile_by_game
            .insert(target_entry.game_id, profile_id);

        Self::save_games_registry(&self.app_data_dir, &guard.games_registry)?;
        Self::save_profiles_registry(&self.app_data_dir, &guard.registry)?;

        Ok(Self::snapshot_profiles(&guard.games_registry, &guard.registry))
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

        let target_game_id = guard
            .registry
            .profiles
            .iter()
            .find(|p| p.id == input.id)
            .map(|p| p.game_id.clone())
            .ok_or_else(|| format!("Profile '{}' not found", input.id))?;

        if guard
            .registry
            .profiles
            .iter()
            .any(|p| p.id != input.id && p.game_id == target_game_id && p.name.eq_ignore_ascii_case(&trimmed_name))
        {
            return Err(format!("Profile '{}' already exists in this game", trimmed_name));
        }

        let entry = guard
            .registry
            .profiles
            .iter_mut()
            .find(|p| p.id == input.id)
            .ok_or_else(|| format!("Profile '{}' not found", input.id))?;

        entry.name = trimmed_name;
        entry.notes = notes;
        Self::save_profiles_registry(&self.app_data_dir, &guard.registry)?;

        Ok(Self::snapshot_profiles(&guard.games_registry, &guard.registry))
    }

    pub async fn delete_profile(&self, profile_id: String) -> Result<ProfilesStateResponse, String> {
        let mut guard = self.inner.write().await;

        if guard.registry.active_profile_id == profile_id {
            return Err("Switch to another profile before deleting the active profile".to_string());
        }

        let target_game_id = guard
            .registry
            .profiles
            .iter()
            .find(|p| p.id == profile_id)
            .map(|p| p.game_id.clone())
            .ok_or_else(|| format!("Profile '{}' not found", profile_id))?;

        let game_profiles_count = guard
            .registry
            .profiles
            .iter()
            .filter(|p| p.game_id == target_game_id)
            .count();

        if game_profiles_count <= 1 {
            return Err("Cannot delete the last remaining profile for this game".to_string());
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
        Self::remove_profile_folder(&self.app_data_dir, &mut guard.registry, &removed).await;

        Self::save_profiles_registry(&self.app_data_dir, &guard.registry)?;
        Ok(Self::snapshot_profiles(&guard.games_registry, &guard.registry))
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

        // 1. Default profile initializes with DSR active and 1 starter account.
        let initial = manager.list_profiles().await;
        assert_eq!(initial.active_game_id, "dsr");
        assert_eq!(initial.active_profile_id, "default");
        assert_eq!(initial.profiles.len(), 1);

        let default_db = manager.active_db().await.expect("active db");
        let default_accounts: Vec<Account> = default_db.select("account").await.unwrap();
        assert_eq!(default_accounts.len(), 1);

        // 2. Create a blank profile inside DSR: must have 0 accounts and become active.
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

        // 5. Rename default profile & test active profile deletion guard.
        let renamed = manager
            .update_profile(UpdateProfileInput {
                id: "default".to_string(),
                name: "Main Farm".to_string(),
                notes: Some("Primary ledger".to_string()),
            })
            .await
            .expect("rename profile");
        assert_eq!(renamed.profiles[0].name, "Main Farm");

        let err_delete_active = manager.delete_profile("default".to_string()).await;
        assert!(err_delete_active.is_err());

        let after_delete = manager
            .delete_profile(clone_id)
            .await
            .expect("delete inactive profile");
        assert_eq!(after_delete.profiles.len(), 2);

        drop(manager);
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[tokio::test]
    async fn test_multigame_switching_custom_games_and_last_profile_recall() {
        let temp_dir =
            std::env::temp_dir().join(format!("test_multigame_{}", Uuid::new_v4().simple()));
        let manager = ProfileManager::init(temp_dir.clone())
            .await
            .expect("Failed to init ProfileManager");

        // 1. Built-in games should contain only dsr & rf.
        let games = manager.list_games().await;
        assert_eq!(games.games.len(), 2);
        assert!(games.games.iter().any(|g| g.id == "dsr"));
        assert!(games.games.iter().any(|g| g.id == "rf"));

        // 2. Switch to RF Online -> auto-creates a clean Default profile for RF.
        let switched_rf = manager
            .switch_game("rf".to_string())
            .await
            .expect("switch to rf");
        assert_eq!(switched_rf.games.active_game_id, "rf");
        let rf_active_game = manager.active_game().await.unwrap();
        assert_eq!(rf_active_game.factions.len(), 3);
        assert_eq!(rf_active_game.available_currencies.len(), 4);

        let rf_db = manager.active_db().await.unwrap();
        let rf_accounts: Vec<Account> = rf_db.select("account").await.unwrap();
        assert_eq!(rf_accounts.len(), 0);

        // Add multi-race accounts inside the SAME RF Online database.
        let now = Utc::now().to_rfc3339();
        for (name, faction) in [("Bot-Bells", "Bellato"), ("Bot-Cora", "Cora")] {
            let _: Option<Account> = rf_db
                .create("account")
                .content(serde_json::json!({
                    "name": name,
                    "faction": faction,
                    "category": "active",
                    "active": true,
                    "created_at": now,
                    "updated_at": now,
                }))
                .await
                .unwrap();
        }
        let rf_accounts_after: Vec<Account> = rf_db.select("account").await.unwrap();
        assert_eq!(rf_accounts_after.len(), 2);

        // 3. Create custom game with 1B scale -> verify auto-activation & unit_divisor.
        let created_custom = manager
            .create_game(CreateGameInput {
                name: "Ragnarok Classic".to_string(),
                code: "RO · Zeny".to_string(),
                currency_name: "Zeny".to_string(),
                available_currencies: vec!["Zeny".to_string()],
                factions: Vec::new(),
                unit_label: "M".to_string(),
                unit_divisor: 1_000_000.0,
                rate_unit_label: "1M".to_string(),
                default_rate: 8_000.0,
            })
            .await
            .expect("create custom game");
        let custom_game_id = created_custom.games.active_game_id.clone();
        assert_eq!(created_custom.games.games.len(), 3);

        // 4. Switch back to DSR -> remembers DSR default profile and keeps DSR intact.
        let back_dsr = manager
            .switch_game("dsr".to_string())
            .await
            .expect("switch back to dsr");
        assert_eq!(back_dsr.profiles.active_profile_id, "default");
        let dsr_accounts: Vec<Account> = manager.active_db().await.unwrap().select("account").await.unwrap();
        assert_eq!(dsr_accounts.len(), 1);

        // 5. Delete non-active custom game cleanly; built-in game cannot be deleted.
        assert!(manager.delete_game("rf".to_string()).await.is_err());
        let after_del_custom = manager
            .delete_game(custom_game_id)
            .await
            .expect("delete custom game");
        assert_eq!(after_del_custom.games.len(), 2);

        drop(manager);
        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
