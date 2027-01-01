use super::*;

use super::{settings::update_settings_tx, trash::preserve_active_children};
/// Every task, deleted ones included: an export has to reproduce the state
/// exactly as it is, otherwise the trash could not come back with it.
pub fn export_tasks(conn: &Connection) -> Result<Vec<Task>, TaskError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {TASK_COLUMNS} FROM tasks ORDER BY tab_id ASC, sort_order ASC"
    ))?;
    let tasks = stmt
        .query_map([], row_to_task)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(tasks)
}

/// Accepts an imported colour only if it is one of the palette hex values we
/// can actually render; anything else falls back to the first palette entry.
fn sanitize_tab_color(raw: &str) -> String {
    let trimmed = raw.trim();
    let known = TAB_COLORS.iter().any(|c| c.eq_ignore_ascii_case(trimmed));
    if known && trimmed.starts_with('#') && trimmed.len() == 7 {
        trimmed.to_ascii_lowercase()
    } else {
        TAB_COLORS[0].to_string()
    }
}

/// Merges exported tabs into the database by id: a tab that is already there is
/// updated, a new one is inserted. Tabs are restored before the tasks that
/// reference them.
pub fn import_tabs(conn: &mut Connection, tabs: &[Tab]) -> Result<(usize, usize), TaskError> {
    let tx = conn.transaction()?;
    let result = import_tabs_tx(&tx, tabs)?;
    tx.commit()?;
    Ok(result)
}

fn import_tabs_tx(tx: &Connection, tabs: &[Tab]) -> Result<(usize, usize), TaskError> {
    if tabs.is_empty() {
        return Ok((0, 0));
    }

    let (mut added, mut updated) = (0usize, 0usize);

    for tab in tabs {
        let name = validation::normalize_title(&tab.name)
            .filter(|n| n.chars().count() <= validation::MAX_TAB_NAME_CHARS)
            .unwrap_or_else(|| DEFAULT_TAB_NAME.to_string());
        let color = sanitize_tab_color(&tab.color);

        let exists: Option<String> = tx
            .query_row("SELECT id FROM tabs WHERE id = ?1", [&tab.id], |row| {
                row.get(0)
            })
            .optional()?
            .flatten();

        if exists.is_some() {
            tx.execute(
                "UPDATE tabs SET name = ?1, color = ?2, sort_order = ?3, updated_at = ?4,
                        deleted_at = ?5
                 WHERE id = ?6",
                rusqlite::params![
                    name,
                    color,
                    tab.sort_order,
                    now_rfc3339(),
                    tab.deleted_at,
                    tab.id
                ],
            )?;
            updated += 1;
        } else {
            tx.execute(
                "INSERT INTO tabs (id, name, color, sort_order, created_at, updated_at, deleted_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                rusqlite::params![
                    tab.id,
                    name,
                    color,
                    tab.sort_order,
                    tab.created_at,
                    now_rfc3339(),
                    tab.deleted_at
                ],
            )?;
            added += 1;
        }
    }

    Ok((added, updated))
}

/// Applies exported settings, so a restore really returns the application to
/// the state it was exported from.
pub fn import_settings(conn: &mut Connection, settings: &AppSettings) -> Result<(), TaskError> {
    update_settings(conn, settings).map(|_| ())
}

/// Merges tasks from an export file.
///
/// Rows are matched by id: a task that already exists is updated, a new one is
/// inserted. Nothing is deleted, so importing an old backup can never lose
/// work that happened after it was taken. Tasks referring to tabs that no
/// longer exist are placed into the first tab instead of vanishing.
pub fn import_tasks(
    conn: &mut Connection,
    tasks: &[Task],
) -> Result<(usize, usize, usize), TaskError> {
    let tx = conn.transaction()?;
    let result = import_tasks_tx(&tx, tasks)?;
    tx.commit()?;
    Ok(result)
}

fn import_tasks_tx(tx: &Connection, tasks: &[Task]) -> Result<(usize, usize, usize), TaskError> {
    if tasks.is_empty() {
        return Ok((0, 0, 0));
    }

    let fallback_tab = ensure_default_tab(tx)?.id;
    let now = now_rfc3339();
    let (mut added, mut updated, mut skipped) = (0usize, 0usize, 0usize);

    // Parents first, so a subtask never arrives before its parent.
    let mut ordered: Vec<&Task> = tasks.iter().collect();
    ordered.sort_by_key(|t| t.parent_id.is_some());

    for task in ordered {
        // An imported title is untrusted input: it must obey the same limit as
        // a typed one, or a hostile file could put megabytes into a single row
        // and blow the layout apart.
        let title = validation::normalize_title(&task.title);
        let Some(title) = title.filter(|s| s.chars().count() <= validation::MAX_TITLE_CHARS) else {
            skipped += 1;
            continue;
        };

        // The same argument applies to the comment, and the limit was missing
        // here: it was enforced on the typed path but not on this one, so a
        // file could hand the UI a field as long as the whole upload limit.
        // A task whose comment is too long loses the comment rather than the
        // task — dropping the task would make an export look like data loss.
        // The file chooses the order, but not beyond what the arithmetic above
        // can step away from: a sort_order at the very edge of i64 would make
        // the next new task overflow.
        let sort_order = task.sort_order.clamp(-SORT_ORDER_LIMIT, SORT_ORDER_LIMIT);
        let comment = task.comment.as_deref().and_then(|raw| {
            let cleaned = raw.trim();
            (!cleaned.is_empty() && cleaned.chars().count() <= validation::MAX_COMMENT_CHARS)
                .then(|| cleaned.to_string())
        });
        let parent_ok = match &task.parent_id {
            // A task may not be its own parent. The database refuses to store
            // that, but refusing here is what keeps the import from dying on a
            // trigger abort halfway through a batch: a task whose parent is
            // missing is imported as a root instead.
            Some(pid) if pid == &task.id => false,
            Some(pid) => tx
                .query_row(
                    "SELECT 1 FROM tasks WHERE id = ?1 AND parent_id IS NULL",
                    [pid],
                    |row| row.get::<_, i64>(0),
                )
                .optional()?
                .is_some(),
            None => true,
        };
        // A subtask whose parent is missing would be invisible, so it is
        // imported as a root task instead of being dropped.
        let parent_id = if parent_ok {
            task.parent_id.clone()
        } else {
            None
        };
        if !parent_ok {
            skipped += 1;
        }
        let tab_id = ensure_task_tab(
            tx,
            task.tab_id
                .clone()
                .filter(|tab| {
                    tx.query_row("SELECT 1 FROM tabs WHERE id = ?1", [tab], |row| {
                        row.get::<_, i64>(0)
                    })
                    .optional()
                    .ok()
                    .flatten()
                    .is_some()
                })
                .or(Some(fallback_tab.clone())),
        )?;

        let exists: Option<String> = tx
            .query_row("SELECT id FROM tasks WHERE id = ?1", [&task.id], |row| {
                row.get(0)
            })
            .optional()?
            .flatten();

        if exists.is_some() {
            tx.execute(
                "UPDATE tasks SET parent_id = ?1, tab_id = ?2, title = ?3, search_text = ?4,
                        updated_at = ?5, completed_at = ?6, deleted_at = ?7, due_date = ?8,
                        comment = ?9, sort_order = ?10, completion_event_id = ?11,
                        auto_completed_by = ?12, not_relevant_at = ?13,
                        not_relevant_event_id = ?14, auto_not_relevant_by = ?15
                 WHERE id = ?16",
                rusqlite::params![
                    parent_id,
                    tab_id,
                    title,
                    crate::db::migrations::fold(&title),
                    now,
                    task.completed_at,
                    task.deleted_at,
                    task.due_date,
                    comment,
                    sort_order,
                    task.completion_event_id,
                    task.auto_completed_by,
                    task.not_relevant_at,
                    task.not_relevant_event_id,
                    task.auto_not_relevant_by,
                    task.id
                ],
            )?;
            updated += 1;
        } else {
            tx.execute(
                "INSERT INTO tasks (id, parent_id, tab_id, title, search_text, created_at,
                        updated_at, completed_at, deleted_at, due_date, comment, sort_order,
                        completion_event_id, auto_completed_by, not_relevant_at,
                        not_relevant_event_id, auto_not_relevant_by)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
                rusqlite::params![
                    task.id,
                    parent_id,
                    tab_id,
                    title,
                    crate::db::migrations::fold(&title),
                    task.created_at,
                    now,
                    task.completed_at,
                    task.deleted_at,
                    task.due_date,
                    comment,
                    sort_order,
                    task.completion_event_id,
                    task.auto_completed_by,
                    task.not_relevant_at,
                    task.not_relevant_event_id,
                    task.auto_not_relevant_by
                ],
            )?;
            added += 1;
        }
    }
    preserve_active_children(tx)?;
    // A former root can become a subtask while its local children are
    // absent from the snapshot. Lift them to the new root's child list.
    tx.execute(
        "UPDATE tasks AS child SET parent_id = parent.parent_id
         FROM tasks AS parent
         WHERE child.parent_id = parent.id AND parent.parent_id IS NOT NULL",
        [],
    )?;
    let invalid: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM tasks c
        JOIN tasks p ON c.parent_id=p.id WHERE p.parent_id IS NOT NULL)",
        [],
        |r| r.get(0),
    )?;
    if invalid {
        return Err(TaskError::ThirdLevelForbidden);
    }
    preserve_active_children(tx)?;
    tx.execute(
        "UPDATE tasks AS child SET tab_id = parent.tab_id
        FROM tasks AS parent WHERE child.parent_id = parent.id
        AND child.tab_id IS NOT parent.tab_id",
        [],
    )?;

    Ok((added, updated, skipped))
}

pub struct ImportCounts {
    pub tabs_added: usize,
    pub tabs_updated: usize,
    pub added: usize,
    pub updated: usize,
    pub skipped: usize,
}

pub fn import_snapshot(
    conn: &mut Connection,
    payload: &crate::domain::transfer::ExportPayload,
) -> Result<ImportCounts, TaskError> {
    let tx = conn.transaction()?;
    let (tabs_added, tabs_updated) =
        import_tabs_tx(&tx, payload.tabs.as_deref().unwrap_or_default())?;
    let (added, updated, skipped) = import_tasks_tx(&tx, &payload.tasks)?;
    // A snapshot can predate local tasks. Do not let the startup sweep
    // treat their imported tab as a pending deletion.
    for tab in payload
        .tabs
        .iter()
        .flatten()
        .filter(|tab| tab.deleted_at.is_some())
    {
        tx.execute(
            "UPDATE tabs SET deleted_at=NULL, updated_at=?1
            WHERE id=?2 AND EXISTS(SELECT 1 FROM tasks WHERE tab_id=?2 AND deleted_at IS NULL)",
            rusqlite::params![now_rfc3339(), tab.id],
        )?;
    }
    ensure_default_tab(&tx)?;
    if let Some(settings) = &payload.settings {
        update_settings_tx(&tx, settings)?;
    }
    tx.commit()?;
    Ok(ImportCounts {
        tabs_added,
        tabs_updated,
        added,
        updated,
        skipped,
    })
}
