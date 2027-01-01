use super::*;

pub fn get_settings(conn: &Connection) -> Result<AppSettings, TaskError> {
    let theme: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'theme'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let show_completed: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'show_completed'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let cascade: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'cascade_complete'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let trash_limit: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'trash_limit'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let auto_delete_days: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'auto_delete_days'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let trash_retention_days: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'trash_retention_days'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let language: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'language'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let expand_subtasks: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'expand_subtasks'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let show_tab_counts: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'show_tab_counts'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let newest_first: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'newest_first'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let auto_update: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'auto_update'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let backup_enabled: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'backup_enabled'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let backup_copies: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'backup_copies'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    Ok(AppSettings {
        theme: theme.unwrap_or_else(|| "system".to_string()),
        show_completed: show_completed.as_deref() == Some("1"),
        // A missing key means the default: completing a parent cascades.
        cascade_complete: cascade.as_deref() != Some("0"),
        trash_limit: trash_limit
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(DEFAULT_TRASH_LIMIT)
            .clamp(TRASH_LIMIT_OFF, MAX_TRASH_LIMIT),
        auto_delete_days: auto_delete_days.and_then(|v| v.parse::<i64>().ok()),
        trash_retention_days: trash_retention_days.and_then(|v| v.parse::<i64>().ok()),
        language: match language.as_deref() {
            Some("en") => "en".to_string(),
            _ => "ru".to_string(),
        },
        // Subtasks are expanded by default.
        expand_subtasks: expand_subtasks.as_deref() != Some("0"),
        show_tab_counts: show_tab_counts.as_deref() != Some("0"),
        // New tasks land on top unless the user reverses it.
        newest_first: newest_first.as_deref() != Some("0"),
        // Updates stay behind the banner unless the user opted in.
        auto_update: auto_update.as_deref() == Some("1"),
        // A copy at launch needs an explicit opt-in: something that writes
        // files without being asked is not a habit this app starts.
        backup_enabled: backup_enabled.as_deref() == Some("1"),
        backup_copies: backup_copies
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(DEFAULT_BACKUP_COPIES)
            .clamp(MIN_BACKUP_COPIES, MAX_BACKUP_COPIES),
    })
}

pub fn update_settings(
    conn: &mut Connection,
    settings: &AppSettings,
) -> Result<AppSettings, TaskError> {
    let tx = conn.transaction()?;
    let result = update_settings_tx(&tx, settings)?;
    tx.commit()?;
    Ok(result)
}

pub(super) fn update_settings_tx(
    tx: &Connection,
    settings: &AppSettings,
) -> Result<AppSettings, TaskError> {
    let theme = AppSettings::validate_theme(&settings.theme).map_err(TaskError::Internal)?;

    tx.execute(
        "INSERT INTO settings (key, value) VALUES ('theme', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [theme],
    )?;
    tx.execute(
        "INSERT INTO settings (key, value) VALUES ('show_completed', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [flag(settings.show_completed)],
    )?;
    tx.execute(
        "INSERT INTO settings (key, value) VALUES ('cascade_complete', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [flag(settings.cascade_complete)],
    )?;
    tx.execute(
        "INSERT INTO settings (key, value) VALUES ('trash_limit', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [settings
            .trash_limit
            .clamp(TRASH_LIMIT_OFF, MAX_TRASH_LIMIT)
            .to_string()],
    )?;
    tx.execute(
        "INSERT INTO settings (key, value) VALUES ('auto_delete_days', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [settings
            .auto_delete_days
            .map(|d| d.to_string())
            .unwrap_or_default()],
    )?;
    tx.execute(
        "INSERT INTO settings (key, value) VALUES ('trash_retention_days', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [settings
            .trash_retention_days
            .map(|d| d.to_string())
            .unwrap_or_default()],
    )?;
    let language = match settings.language.as_str() {
        "en" => "en",
        _ => "ru",
    };
    tx.execute(
        "INSERT INTO settings (key, value) VALUES ('language', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [language],
    )?;
    tx.execute(
        "INSERT INTO settings (key, value) VALUES ('expand_subtasks', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [flag(settings.expand_subtasks)],
    )?;
    tx.execute(
        "INSERT INTO settings (key, value) VALUES ('show_tab_counts', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [flag(settings.show_tab_counts)],
    )?;
    tx.execute(
        "INSERT INTO settings (key, value) VALUES ('newest_first', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [flag(settings.newest_first)],
    )?;
    tx.execute(
        "INSERT INTO settings (key, value) VALUES ('auto_update', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [flag(settings.auto_update)],
    )?;
    tx.execute(
        "INSERT INTO settings (key, value) VALUES ('backup_enabled', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [flag(settings.backup_enabled)],
    )?;
    tx.execute(
        "INSERT INTO settings (key, value) VALUES ('backup_copies', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [settings
            .backup_copies
            .clamp(MIN_BACKUP_COPIES, MAX_BACKUP_COPIES)
            .to_string()],
    )?;

    get_settings(tx)
}

fn flag(value: bool) -> &'static str {
    if value {
        "1"
    } else {
        "0"
    }
}
