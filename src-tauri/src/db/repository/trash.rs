use super::*;

fn collect_all_descendants(tx: &Connection, root_id: &str) -> Result<Vec<Task>, TaskError> {
    let mut collected: Vec<Task> = Vec::new();
    let mut queue = vec![root_id.to_string()];
    while let Some(current) = queue.pop() {
        let children = {
            let mut stmt = tx.prepare(&format!(
                "SELECT {TASK_COLUMNS} FROM tasks WHERE parent_id = ?1"
            ))?;
            let rows = stmt
                .query_map([&current], row_to_task)?
                .collect::<Result<Vec<_>, _>>()?;
            rows
        };
        for child in children {
            queue.push(child.id.clone());
            collected.push(child);
        }
    }
    Ok(collected)
}

/// Permanently removes a soft-deleted task (and all of its subtasks).
/// This cannot be undone, so the UI must confirm first.
///
/// Refuses to touch a task that is still active: the command is reachable from
/// the webview, and an active task must go through soft delete first so it
/// stays recoverable.
pub fn purge_task(conn: &mut Connection, id: &str) -> Result<Vec<Task>, TaskError> {
    let tx = conn.transaction()?;
    preserve_active_children(&tx)?;
    let target = get_task_row(&tx, id, true)?;
    if target.deleted_at.is_none() {
        return Err(TaskError::NotDeleted(id.to_string()));
    }
    let mut doomed = vec![target.clone()];
    doomed.extend(collect_all_descendants(&tx, id)?);

    // Children first so the foreign key never dangles mid-transaction.
    let mut ids: Vec<String> = doomed.iter().map(|t| t.id.clone()).collect();
    ids.sort_by_key(|child_id| {
        doomed
            .iter()
            .position(|t| &t.id == child_id)
            .unwrap_or(usize::MAX)
    });
    ids.reverse();
    for task_id in ids {
        tx.execute("DELETE FROM tasks WHERE id = ?1", [&task_id])?;
    }
    purge_emptied_tabs(&tx)?;
    tx.commit()?;
    Ok(doomed)
}

/// Removes what has sat in the trash longer than `days`, for good. Runs when the
/// UI loads, like the completed-task sweep. Returns the tasks removed.
///
/// The unit is the tree, and the countdown starts at the *last* moment it
/// entered the trash. Deleting a parent stamps the whole tree at once, so a
/// subtask that arrived afterwards would otherwise be removed the same second
/// it was thrown away — nobody had a chance to change their mind about it.
///
/// A subtree deleted on its own is its own unit: its parent is still in the
/// list, and there is no tree to speak of.
pub fn purge_trash_by_age(conn: &mut Connection, days: i64) -> Result<Vec<Task>, TaskError> {
    if days <= 0 {
        return Ok(Vec::new());
    }
    let tx = conn.transaction()?;
    preserve_active_children(&tx)?;

    // One query for the same reason as `purge_completed_tasks`: a tree that
    // entered the trash between two lookups must not be swept by the very
    // check written to protect it.
    let expired: Vec<Task> = {
        let mut stmt = tx.prepare(&format!(
            "SELECT {TASK_COLUMNS}
             FROM tasks AS root
             WHERE root.deleted_at IS NOT NULL
               AND (
                   root.parent_id IS NULL
                   OR NOT EXISTS (
                       SELECT 1 FROM tasks AS alive
                       WHERE alive.id = root.parent_id
                         AND alive.deleted_at IS NOT NULL
                   )
               )
               AND datetime((
                   SELECT MAX(gone.deleted_at) FROM tasks AS gone
                   WHERE gone.id = root.id OR gone.parent_id = root.id
               )) < datetime('now', ?1)"
        ))?;
        let rows = stmt
            .query_map([format!("-{days} days")], row_to_task)?
            .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let mut removed: Vec<Task> = Vec::new();
    for root in expired {
        let mut doomed = vec![root];
        let root_id = doomed[0].id.clone();
        doomed.extend(collect_all_descendants(&tx, &root_id)?);

        // Children first so the foreign key never dangles mid-transaction.
        let mut ids: Vec<String> = doomed.iter().map(|t| t.id.clone()).collect();
        ids.sort_by_key(|child_id| {
            doomed
                .iter()
                .position(|t| &t.id == child_id)
                .unwrap_or(usize::MAX)
        });
        ids.reverse();
        for task_id in ids {
            tx.execute("DELETE FROM tasks WHERE id = ?1", [&task_id])?;
        }
        removed.extend(doomed);
    }
    purge_emptied_tabs(&tx)?;
    tx.commit()?;
    Ok(removed)
}

/// Evicts the oldest tasks once the trash is full, and reports what went.
///
/// The oldest goes because it is the one the user has had longest to recover.
/// A task leaves together with its subtasks, the same rule the per-task
/// permanent delete already follows: a parent without its children would leave
/// them in the trash belonging to nothing, where no list would show them.
///
/// The count may end up below the limit rather than exactly at it, and that is
/// correct: keeping a parent and half its subtasks is worse than keeping fewer.
pub fn trim_trash(conn: &mut Connection, limit: i64) -> Result<Vec<Task>, TaskError> {
    // Zero is a choice, not a small number: the rule is off and the trash
    // grows without a bound.
    if limit <= TRASH_LIMIT_OFF {
        return Ok(Vec::new());
    }
    let limit = limit.min(MAX_TRASH_LIMIT);
    let tx = conn.transaction()?;
    preserve_active_children(&tx)?;

    let overflowing: Vec<String> = {
        let mut stmt = tx.prepare(
            "SELECT id FROM tasks WHERE deleted_at IS NOT NULL
             ORDER BY deleted_at DESC, sort_order ASC
             LIMIT -1 OFFSET ?1",
        )?;
        let rows = stmt
            .query_map([limit], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        rows
    };
    if overflowing.is_empty() {
        return Ok(Vec::new());
    }

    let mut evicted: Vec<Task> = Vec::new();
    for id in overflowing {
        // A parent may already have gone with its own descendants.
        let gone = tx
            .query_row("SELECT 1 FROM tasks WHERE id = ?1", [&id], |r| {
                r.get::<_, i64>(0)
            })
            .optional()?
            .is_none();
        if gone {
            continue;
        }
        let doomed = {
            let root = get_task_row(&tx, &id, true)?;
            let mut all = vec![root];
            all.extend(collect_all_descendants(&tx, &id)?);
            all
        };
        let mut ids: Vec<String> = doomed.iter().map(|task| task.id.clone()).collect();
        // Children first, so the foreign key never dangles mid-transaction.
        ids.reverse();
        for task_id in &ids {
            tx.execute("DELETE FROM tasks WHERE id = ?1", [task_id])?;
        }
        evicted.extend(doomed);
    }

    purge_emptied_tabs(&tx)?;
    tx.commit()?;
    Ok(evicted)
}

// A merge can delete a parent while leaving newer local children active.
// Keep those children visible and outside every permanent deletion path.
pub(super) fn preserve_active_children(tx: &Connection) -> Result<(), TaskError> {
    tx.execute(
        "UPDATE tasks SET parent_id = NULL, updated_at = ?1
        WHERE deleted_at IS NULL AND parent_id IN
        (SELECT id FROM tasks WHERE deleted_at IS NOT NULL)",
        [now_rfc3339()],
    )?;
    Ok(())
}

/// Permanently removes only rows counted in the trash.
pub fn purge_all_deleted(conn: &mut Connection) -> Result<usize, TaskError> {
    let tx = conn.transaction()?;
    preserve_active_children(&tx)?;
    let removed = tx.execute("DELETE FROM tasks WHERE deleted_at IS NOT NULL", [])?;
    purge_emptied_tabs(&tx)?;
    tx.commit()?;
    Ok(removed)
}

/// Soft-deleted root tasks (newest first), for the restore section in settings.
pub fn list_deleted_roots(conn: &Connection, limit: i64) -> Result<Vec<Task>, TaskError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {TASK_COLUMNS} FROM tasks WHERE deleted_at IS NOT NULL AND parent_id IS NULL ORDER BY deleted_at DESC LIMIT ?1"
    ))?;
    let tasks = stmt
        .query_map([limit], row_to_task)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(tasks)
}
