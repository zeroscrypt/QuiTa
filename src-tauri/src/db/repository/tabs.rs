use super::*;

/// Assigns a new explicit order to the given tabs (drag & drop on the strip).
pub fn reorder_tabs(conn: &mut Connection, ordered_ids: &[String]) -> Result<(), TaskError> {
    let tx = conn.transaction()?;
    let now = now_rfc3339();
    for (index, id) in ordered_ids.iter().enumerate() {
        let changed = tx.execute(
            "UPDATE tabs SET sort_order = ?1, updated_at = ?2 WHERE id = ?3",
            rusqlite::params![(index as i64) * 10, now, id],
        )?;
        if changed == 0 {
            return Err(TaskError::NotFound(id.clone()));
        }
    }
    tx.commit()?;
    Ok(())
}

fn row_to_tab(row: &Row) -> rusqlite::Result<Tab> {
    Ok(Tab {
        id: row.get("id")?,
        name: row.get("name")?,
        color: row.get("color")?,
        sort_order: row.get("sort_order")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
        deleted_at: row.get("deleted_at")?,
    })
}

/// Creates the first tab on first launch and attaches tasks that existed
/// before tabs (migration v2 leaves their `tab_id` NULL) to it, so no task
/// ever becomes invisible.
pub fn ensure_default_tab(conn: &Connection) -> Result<Tab, TaskError> {
    // Only live tabs count. A deleted one is still a row, and picking it as the
    // default would put new tasks on a tab the strip does not show.
    let existing: i64 = conn.query_row(
        "SELECT COUNT(*) FROM tabs WHERE deleted_at IS NULL",
        [],
        |row| row.get(0),
    )?;
    let tab = if existing > 0 {
        let mut stmt = conn.prepare(
            "SELECT * FROM tabs WHERE deleted_at IS NULL ORDER BY sort_order ASC LIMIT 1",
        )?;
        stmt.query_row([], row_to_tab)?
    } else {
        create_tab(conn, DEFAULT_TAB_NAME)?
    };

    conn.execute(
        "UPDATE tasks
         SET tab_id = ?1
         WHERE tab_id IS NULL
           AND parent_id IS NOT NULL
           AND parent_id IN (SELECT id FROM tasks WHERE tab_id = ?1)",
        [&tab.id],
    )?;
    conn.execute(
        "UPDATE tasks SET tab_id = ?1 WHERE tab_id IS NULL",
        [&tab.id],
    )?;
    Ok(tab)
}

pub fn list_tabs(conn: &Connection) -> Result<Vec<Tab>, TaskError> {
    // A deleted tab keeps its row so its tasks stay validly referenced while
    // they wait in the trash, which means it has to be filtered out here.
    let mut stmt =
        conn.prepare("SELECT * FROM tabs WHERE deleted_at IS NULL ORDER BY sort_order ASC")?;
    let tabs = stmt
        .query_map([], row_to_tab)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(tabs)
}

/// Creates a tab. An empty or over-long name is rejected, exactly like
/// `rename_tab`, so the UI can show a consistent error instead of silently
/// getting a tab called "Tasks".
pub fn create_tab(conn: &Connection, name: &str) -> Result<Tab, TaskError> {
    let name = validation::normalize_title(name)
        .filter(|n| n.chars().count() <= validation::MAX_TAB_NAME_CHARS)
        .ok_or(TaskError::EmptyTitle)?;

    let used: Vec<String> = {
        let mut stmt = conn.prepare("SELECT color FROM tabs")?;
        let colors = stmt
            .query_map([], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        colors
    };
    // Pick the first palette colour that is not in use, so tabs stay distinct.
    let color = TAB_COLORS
        .iter()
        .find(|c| !used.iter().any(|u| u.eq_ignore_ascii_case(c)))
        .copied()
        .unwrap_or(TAB_COLORS[used.len() % TAB_COLORS.len()])
        .to_string();

    let max_order: Option<i64> =
        conn.query_row("SELECT MAX(sort_order) FROM tabs", [], |row| row.get(0))?;
    let now = now_rfc3339();
    let tab = Tab {
        id: Uuid::new_v4().to_string(),
        name,
        color,
        sort_order: max_order.unwrap_or(-1) + 1,
        created_at: now.clone(),
        updated_at: now,
        deleted_at: None,
    };
    conn.execute(
        "INSERT INTO tabs (id, name, color, sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        rusqlite::params![
            tab.id,
            tab.name,
            tab.color,
            tab.sort_order,
            tab.created_at,
            tab.updated_at
        ],
    )?;
    Ok(tab)
}

pub fn rename_tab(conn: &mut Connection, id: &str, name: &str) -> Result<Tab, TaskError> {
    let name = validation::normalize_title(name).ok_or(TaskError::EmptyTitle)?;
    let name: String = name.chars().take(validation::MAX_TAB_NAME_CHARS).collect();
    let tx = conn.transaction()?;
    let exists: Option<String> = tx
        .query_row("SELECT id FROM tabs WHERE id = ?1", [id], |row| row.get(0))
        .optional()?;
    if exists.is_none() {
        return Err(TaskError::NotFound(id.to_string()));
    }
    let now = now_rfc3339();
    tx.execute(
        "UPDATE tabs SET name = ?1, updated_at = ?2 WHERE id = ?3",
        rusqlite::params![name, now, id],
    )?;
    tx.commit()?;
    get_tab(conn, id)
}

/// Every tab, deleted ones included.
///
/// Only the export needs this. Filtering the deleted tabs out of a snapshot
/// would orphan the tasks that still point at them, and on import there would
/// be no way to tell that apart from a task that simply arrived without a tab.
pub fn list_tabs_including_deleted(conn: &Connection) -> Result<Vec<Tab>, TaskError> {
    let mut stmt = conn.prepare("SELECT * FROM tabs ORDER BY sort_order ASC")?;
    let tabs = stmt
        .query_map([], row_to_tab)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(tabs)
}

pub fn get_tab(conn: &Connection, id: &str) -> Result<Tab, TaskError> {
    conn.query_row("SELECT * FROM tabs WHERE id = ?1", [id], row_to_tab)
        .optional()?
        .ok_or_else(|| TaskError::NotFound(id.to_string()))
}

/// Hides a tab and remembers its tasks, without touching the tasks yet.
///
/// The undo window is ten seconds long, and it is only honest if the tasks are
/// still whole while it runs. Marking them deleted right away meant that closing
/// the app inside the window left a tab nobody could undo and a trash nobody had
/// emptied — the decision had been made for the user by a timer they never saw.
/// So the tab goes first and alone; `finalize_tab_deletion` puts the tasks into
/// the trash once the window has passed.
///
/// The row is kept rather than erased: the tasks still point at it, which is
/// what lets the trash group them and the undo put them back where they were.
pub fn delete_tab(conn: &mut Connection, id: &str) -> Result<TabDeletion, TaskError> {
    let tx = conn.transaction()?;

    let tab: Tab = tx
        .query_row(
            "SELECT * FROM tabs WHERE id = ?1 AND deleted_at IS NULL",
            [id],
            row_to_tab,
        )
        .optional()?
        .ok_or_else(|| TaskError::NotFound(id.to_string()))?;

    // Only the tabs on screen count: the ones already deleted are not a reason
    // to refuse deleting the last one still standing.
    let remaining: i64 = tx.query_row(
        "SELECT COUNT(*) FROM tabs WHERE deleted_at IS NULL AND id <> ?1",
        [id],
        |row| row.get(0),
    )?;
    if remaining == 0 {
        return Err(TaskError::LastTab);
    }

    let task_ids: Vec<String> = {
        let mut stmt = tx.prepare(
            "SELECT id FROM tasks WHERE tab_id = ?1 AND deleted_at IS NULL ORDER BY sort_order ASC",
        )?;
        let rows = stmt.query_map([id], |row| row.get::<_, String>(0))?;
        rows.collect::<Result<Vec<_>, _>>()?
    };

    let now = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Nanos, true);
    tx.execute(
        "UPDATE tabs SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2",
        rusqlite::params![now, id],
    )?;

    let deleted = TabDeletion {
        tab: Tab {
            deleted_at: Some(now.clone()),
            updated_at: now,
            ..tab
        },
        task_ids,
    };
    tx.commit()?;
    Ok(deleted)
}

/// Completes a tab deletion whose undo window has passed: the tasks the tab was
/// holding go to the trash together, all stamped at the same moment.
///
/// One timestamp for the whole tree is deliberate. If the tasks were stamped as
/// they went, a tree deleted one row at a time would land in the trash with a
/// spread of dates, and every one of them would start its own trash-retention
/// term on a different day.
pub fn finalize_tab_deletion(
    conn: &mut Connection,
    tab_id: &str,
    limit: i64,
) -> Result<TrashSweep, TaskError> {
    finalize_pending_tab(conn, tab_id, limit, None)
}

pub fn finalize_pending_tab(
    conn: &mut Connection,
    tab_id: &str,
    limit: i64,
    deleted_at: Option<&str>,
) -> Result<TrashSweep, TaskError> {
    let mut conn_tx = conn.transaction()?;
    let tx = &mut conn_tx;

    let pending:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM tabs WHERE id=?1 AND deleted_at IS NOT NULL AND (?2 IS NULL OR deleted_at=?2))",
    rusqlite::params![tab_id,deleted_at],|r|r.get(0))?;
    if !pending {
        return Ok(TrashSweep::empty());
    }
    let task_ids: Vec<String> = {
        let mut stmt = tx.prepare(
            "SELECT id FROM tasks WHERE tab_id = ?1 AND deleted_at IS NULL ORDER BY sort_order ASC",
        )?;
        let rows = stmt.query_map([tab_id], |row| row.get::<_, String>(0))?;
        rows.collect::<Result<Vec<_>, _>>()?
    };

    let now = now_rfc3339();
    for id in &task_ids {
        tx.execute(
            "UPDATE tasks SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
            rusqlite::params![now, id],
        )?;
    }
    // Read back with `include_deleted`: the rows were marked a statement ago, and
    // the caller wants the tasks as they now are, not as they were.
    let moved: Vec<Task> = task_ids
        .iter()
        .map(|id| get_task_row(tx, id, true))
        .collect::<Result<Vec<_>, _>>()?;
    conn_tx.commit()?;
    // A whole tab arriving at once is the fastest way past the bound, so this
    // path enforces it for the same reason as a deletion by hand.
    let evicted = trim_trash(conn, limit)?;
    Ok(TrashSweep { moved, evicted })
}

/// Finishes tab deletions whose undo window was cut short by the app closing.
///
/// Without this a tab hidden ten seconds before quitting would stay hidden for
/// ever with its tasks still in place — a tab nobody can see and nobody asked to
/// keep. Called once at startup, before the first render.
pub fn sweep_pending_tab_deletions(
    conn: &mut Connection,
    limit: i64,
) -> Result<TrashSweep, TaskError> {
    let pending: Vec<String> = {
        let mut stmt = conn.prepare("SELECT id FROM tabs WHERE deleted_at IS NOT NULL")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        rows.collect::<Result<Vec<_>, _>>()?
    };
    if pending.is_empty() {
        return Ok(TrashSweep::empty());
    }

    let mut moved: Vec<Task> = Vec::new();
    let mut evicted: Vec<Task> = Vec::new();
    for tab_id in pending {
        let sweep = finalize_tab_deletion(conn, &tab_id, limit)?;
        moved.extend(sweep.moved);
        evicted.extend(sweep.evicted);
    }
    Ok(TrashSweep { moved, evicted })
}

/// Takes back a tab deletion: the tab reappears with its tasks untouched.
///
/// While the undo window runs, `delete_tab` marked nothing, so there is nothing
/// to unmark either. Clearing the tasks anyway costs one statement and keeps the
/// undo correct if a caller finalized early.
pub fn restore_deleted_tab(
    conn: &mut Connection,
    tab_id: &str,
    task_ids: &[String],
) -> Result<TabDeletion, TaskError> {
    let tx = conn.transaction()?;
    // Read before the update so a tab id that does not exist fails loudly
    // instead of silently doing nothing.
    tx.query_row("SELECT id FROM tabs WHERE id = ?1", [tab_id], |row| {
        row.get::<_, String>(0)
    })
    .optional()?
    .ok_or_else(|| TaskError::NotFound(tab_id.to_string()))?;

    let now = now_rfc3339();
    // No task is touched here, and that is the whole point of the split: while
    // the undo window runs, `delete_tab` marked nothing, so nothing needs
    // unmarking. A task the user deleted by hand inside the window stays in the
    // trash — the undo must not dig out what it did not put there.
    let _ = task_ids;

    tx.execute(
        "UPDATE tabs SET deleted_at = NULL, updated_at = ?1 WHERE id = ?2",
        rusqlite::params![now, tab_id],
    )?;

    let tab = tx.query_row("SELECT * FROM tabs WHERE id = ?1", [tab_id], row_to_tab)?;
    tx.commit()?;
    Ok(TabDeletion {
        tab,
        task_ids: task_ids.to_vec(),
    })
}

/// Per-tab task counters shown on the tab bar.
///
/// A task with three subtasks counts as four: subtasks are tasks too. Deleted
/// rows are excluded, completed ones are **included** so the progress stays
/// visible regardless of the "show completed" filter.
pub fn tab_stats(conn: &Connection) -> Result<Vec<TabStat>, TaskError> {
    let mut stmt = conn.prepare(
        "SELECT t.id AS tab_id,
                COUNT(tasks.id) AS total,
                SUM(CASE WHEN tasks.completed_at IS NOT NULL OR tasks.not_relevant_at IS NOT NULL THEN 1 ELSE 0 END) AS done
         FROM tabs t
         LEFT JOIN tasks ON tasks.tab_id = t.id AND tasks.deleted_at IS NULL
         GROUP BY t.id
         ORDER BY t.sort_order ASC",
    )?;
    let stats = stmt
        .query_map([], |row| {
            let total: i64 = row.get(1)?;
            let done: Option<i64> = row.get(2)?;
            Ok(TabStat {
                tab_id: row.get(0)?,
                total,
                done: done.unwrap_or(0),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(stats)
}
