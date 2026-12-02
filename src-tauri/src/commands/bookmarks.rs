//! Bookmark commands. Each works on the bookmarks of the notebox open in the
//! calling window, kept in its `.inkycap/local.json` (see [`crate::bookmarks`]).
//! Every change is announced to that window with
//! [`AppEvent::BookmarksChanged`], so its Bookmarks pane reloads without the
//! caller having to ask.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::bookmarks::{self, Bookmark, BookmarkKind};
use crate::errors::InkyCapError;
use crate::events::{publish, AppEvent, Audience};
use crate::notebox_settings::{load_local_state, update_local_state};
use crate::state::AppState;

/// Return the open notebox's bookmarks in their stored order, with absolute
/// paths. Empty when no notebox is open.
#[tauri::command]
pub async fn list_bookmarks(
    state: State<'_, AppState>,
    window: WebviewWindow,
) -> Result<Vec<Bookmark>, InkyCapError> {
    let Ok(root) = notebox_root(&state, &window).await else {
        return Ok(Vec::new());
    };
    let local = tokio::task::spawn_blocking({
        let root = root.clone();
        move || load_local_state(&root)
    })
    .await
    .map_err(task_failed)?;
    Ok(bookmarks::to_frontend(&root, &local.bookmarks))
}

/// Add a bookmark of the given kind to the open notebox; returns its ID, or the
/// ID of the equivalent bookmark already there. A path must be inside the
/// notebox.
#[tauri::command]
pub async fn add_bookmark(
    kind: BookmarkKind,
    state: State<'_, AppState>,
    window: WebviewWindow,
    app: AppHandle,
) -> Result<String, InkyCapError> {
    let root = notebox_root(&state, &window).await?;
    let id = update_bookmarks(root, move |root, list| {
        let kind = bookmarks::to_stored(root, kind)?;
        Ok(bookmarks::add_bookmark(list, kind))
    })
    .await?;
    announce(&app, &window);
    Ok(id)
}

/// Remove a bookmark by ID; returns whether it existed.
#[tauri::command]
pub async fn remove_bookmark(
    bookmark_id: String,
    state: State<'_, AppState>,
    window: WebviewWindow,
    app: AppHandle,
) -> Result<bool, InkyCapError> {
    let root = notebox_root(&state, &window).await?;
    let removed = update_bookmarks(root, move |_, list| {
        Ok(bookmarks::remove_bookmark(list, &bookmark_id))
    })
    .await?;
    if removed {
        announce(&app, &window);
    }
    Ok(removed)
}

/// Move a bookmark from one position to another in the stored order.
#[tauri::command]
pub async fn reorder_bookmarks(
    from_index: usize,
    to_index: usize,
    state: State<'_, AppState>,
    window: WebviewWindow,
    app: AppHandle,
) -> Result<(), InkyCapError> {
    let root = notebox_root(&state, &window).await?;
    update_bookmarks(root, move |_, list| {
        bookmarks::reorder_bookmark(list, from_index, to_index);
        Ok(())
    })
    .await?;
    announce(&app, &window);
    Ok(())
}

/// After a rename or move inside the window's notebox, point its bookmarks at
/// the new location and refresh the Bookmarks pane. `old` and `new` are the
/// absolute paths of the renamed file or folder. Failures are logged, since
/// the rename itself has already happened.
pub(crate) async fn rebase_for_rename(
    state: &AppState,
    window: &WebviewWindow,
    old: &Path,
    new: &Path,
) {
    let session = state.session(window.label()).await;
    let Ok(storage) = session.get_storage().await else {
        return;
    };
    let relative = |p: &Path| {
        crate::storage::to_frontend_string(&crate::commands::file_ops::notebox_relative_path(
            p, &storage,
        ))
    };
    let (old, new) = (relative(old), relative(new));
    let root = storage.canonical_root().to_path_buf();
    let changed = update_bookmarks(root, move |_, list| {
        Ok(bookmarks::rewrite_paths_for_rename(list, &old, &new))
    })
    .await;
    match changed {
        Ok(true) => announce(window.app_handle(), window),
        Ok(false) => {}
        Err(e) => log::warn!("failed to update bookmarks after a rename: {e}"),
    }
}

/// The canonical root of the notebox open in `window`.
async fn notebox_root(state: &AppState, window: &WebviewWindow) -> Result<PathBuf, InkyCapError> {
    let session = state.session(window.label()).await;
    Ok(session.get_storage().await?.canonical_root().to_path_buf())
}

/// Change the notebox's bookmark list in `local.json`, off the async runtime.
/// `change` gets the canonical root and the stored list.
async fn update_bookmarks<R: Send + 'static>(
    root: PathBuf,
    change: impl FnOnce(&Path, &mut Vec<Bookmark>) -> Result<R, InkyCapError> + Send + 'static,
) -> Result<R, InkyCapError> {
    tokio::task::spawn_blocking(move || {
        update_local_state(&root, |local| change(&root, &mut local.bookmarks))?
    })
    .await
    .map_err(task_failed)?
}

fn task_failed(e: tokio::task::JoinError) -> InkyCapError {
    InkyCapError::Io(std::io::Error::other(format!("bookmark task failed: {e}")))
}

fn announce(app: &AppHandle, window: &WebviewWindow) {
    publish(
        app,
        Audience::Window(window.label()),
        AppEvent::BookmarksChanged,
    );
}
