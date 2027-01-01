use super::*;

/// Builds a LIKE pattern with escaped wildcards.
fn like_pattern(query: &str) -> String {
    let mut out = String::with_capacity(query.len() + 2);
    out.push('%');
    for c in query.chars() {
        if matches!(c, '%' | '_' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('%');
    out
}

/// Local search over titles. Soft-deleted and completed tasks are excluded by
/// default. Subtask matches are returned with their parent's title so the UI
/// can show context and expand the parent.
///
/// Both sides of the comparison are folded in Rust: the stored `search_text`
/// column and the pattern built here. Folding only the stored side would trade
/// one bug for another, since SQLite compares non-ASCII byte for byte.
pub fn search_tasks(
    conn: &Connection,
    query: &str,
    tab_id: Option<&str>,
) -> Result<SearchResult, TaskError> {
    let pattern = like_pattern(&crate::db::migrations::fold(query));

    let mut stmt = conn.prepare(&format!(
        "SELECT {TASK_COLUMNS} FROM tasks
         WHERE parent_id IS NULL AND deleted_at IS NULL
            AND completed_at IS NULL AND not_relevant_at IS NULL
           AND (?2 IS NULL OR tab_id = ?2)
           AND search_text LIKE ?1 ESCAPE '\\'
         ORDER BY sort_order ASC"
    ))?;
    let roots = stmt
        .query_map(rusqlite::params![pattern, tab_id], row_to_task)?
        .collect::<Result<Vec<_>, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT t.id AS t_id, t.parent_id AS t_parent_id, t.tab_id AS t_tab_id, t.title AS t_title,
                    t.created_at AS t_created_at, t.updated_at AS t_updated_at,
                    t.completed_at AS t_completed_at, t.deleted_at AS t_deleted_at,
                    t.due_date AS t_due_date, t.comment AS t_comment, t.sort_order AS t_sort_order,
                    t.completion_event_id AS t_completion_event_id,
                    t.auto_completed_by AS t_auto_completed_by,
                    t.not_relevant_at AS t_not_relevant_at,
                    t.not_relevant_event_id AS t_not_relevant_event_id,
                    t.auto_not_relevant_by AS t_auto_not_relevant_by,
                    p.id AS p_id, p.parent_id AS p_parent_id, p.title AS p_title,
                    p.created_at AS p_created_at, p.updated_at AS p_updated_at,
                    p.completed_at AS p_completed_at, p.deleted_at AS p_deleted_at,
                    p.due_date AS p_due_date, p.comment AS p_comment, p.sort_order AS p_sort_order,
                    p.completion_event_id AS p_completion_event_id,
                    p.auto_completed_by AS p_auto_completed_by,
                    p.not_relevant_at AS p_not_relevant_at,
                    p.not_relevant_event_id AS p_not_relevant_event_id,
                    p.auto_not_relevant_by AS p_auto_not_relevant_by
             FROM tasks t
             JOIN tasks p ON p.id = t.parent_id
             WHERE t.parent_id IS NOT NULL AND t.deleted_at IS NULL
               AND t.completed_at IS NULL AND t.not_relevant_at IS NULL
               AND (?2 IS NULL OR t.tab_id = ?2)
               AND t.search_text LIKE ?1 ESCAPE '\\'
             ORDER BY t.sort_order ASC",
    )?;
    let matched_subtasks = stmt
        .query_map(rusqlite::params![pattern, tab_id], |row| {
            let task = Task {
                id: row.get("t_id")?,
                parent_id: row.get("t_parent_id")?,
                tab_id: row.get("t_tab_id")?,
                title: row.get("t_title")?,
                created_at: row.get("t_created_at")?,
                updated_at: row.get("t_updated_at")?,
                completed_at: row.get("t_completed_at")?,
                deleted_at: row.get("t_deleted_at")?,
                due_date: row.get("t_due_date")?,
                comment: row.get("t_comment")?,
                sort_order: row.get("t_sort_order")?,
                completion_event_id: row.get("t_completion_event_id")?,
                auto_completed_by: row.get("t_auto_completed_by")?,
                not_relevant_at: row.get("t_not_relevant_at")?,
                not_relevant_event_id: row.get("t_not_relevant_event_id")?,
                auto_not_relevant_by: row.get("t_auto_not_relevant_by")?,
            };
            let parent = Task {
                id: row.get("p_id")?,
                parent_id: row.get("p_parent_id")?,
                tab_id: row.get("t_tab_id")?,
                title: row.get("p_title")?,
                created_at: row.get("p_created_at")?,
                updated_at: row.get("p_updated_at")?,
                completed_at: row.get("p_completed_at")?,
                deleted_at: row.get("p_deleted_at")?,
                due_date: row.get("p_due_date")?,
                comment: row.get("p_comment")?,
                sort_order: row.get("p_sort_order")?,
                completion_event_id: row.get("p_completion_event_id")?,
                auto_completed_by: row.get("p_auto_completed_by")?,
                not_relevant_at: row.get("p_not_relevant_at")?,
                not_relevant_event_id: row.get("p_not_relevant_event_id")?,
                auto_not_relevant_by: row.get("p_auto_not_relevant_by")?,
            };
            Ok(MatchedSubtask { task, parent })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(SearchResult {
        roots,
        matched_subtasks,
    })
}
