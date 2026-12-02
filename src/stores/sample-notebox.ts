// Creating and opening a copy of the bundled sample notebox: a small, complete
// notebox of example notes for exploring InkyCap and practising on. The copy is
// an ordinary notebox that belongs to the user (see src-tauri/src/sample_notebox.rs).

import { open } from "@tauri-apps/plugin-dialog";
import * as ipc from "../lib/ipc";
import { t } from "../lib/i18n";
import { homeDirDefault } from "../lib/dialog-defaults";
import type { NoteboxInfo } from "../lib/types";
import { openNotebox } from "./notebox";
import { openTab } from "./tabs";

/**
 * Ask where to put the sample notebox, write a copy there in a new folder,
 * open it, and show its Start Here note.
 *
 * Returns the opened notebox, or `null` if the user cancelled the folder
 * dialog or the notebox opened in another window. Errors are thrown for the
 * caller to report.
 */
export async function createAndOpenSampleNotebox(): Promise<NoteboxInfo | null> {
  const parent = await open({
    directory: true,
    multiple: false,
    title: t("sampleNotebox.chooseFolderTitle"),
    defaultPath: await homeDirDefault(),
  });
  if (!parent) return null;

  const created = await ipc.createSampleNotebox(parent, t("sampleNotebox.folderName"));
  const info = await openNotebox(created.notebox_path);
  if (info) {
    const title = created.start_note_path.split("/").pop() ?? created.start_note_path;
    openTab({ type: "file", title, path: created.start_note_path });
  }
  return info;
}
