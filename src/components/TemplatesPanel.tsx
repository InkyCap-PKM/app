// Scaffolds, document templates and packages, shown as a left-sidebar pane
// (mode "templates") opened by the LayoutTemplate toolbar button.
//
// Locations:
//   .inkycap/scaffolds/             note body scaffolds
//   .inkycap/packages/<ns>/<n>/<v>/ Typst packages (templates and libraries)
//
// Typst needs the `<namespace>/<name>/<version>/` layout to resolve
// `@preview/name:version`. `@preview` is the Typst Universe registry; `@local/`
// is the user's own.

import { Component, For, Show, createEffect, createResource, createSignal } from "solid-js";
import { attachListNav } from "../lib/list-nav";
import {
  Pyramid,
  Layers2,
  Box,
  Plus,
  RefreshCw,
  Download,
  FolderInput,
  FolderOpen,
  Copy,
  CircleAlert,
  Trash2,
  Info,
} from "lucide-solid";
import * as ipc from "../lib/ipc";
import { activeNotePath, openTab } from "../stores/tabs";
import { isScaffoldFile, packageSpecOfFile } from "../stores/package-reference";
import { pathEquals } from "../lib/paths";
import { PACKAGES_CHANGED_EVENT } from "../lib/package-palette";
import { promptText, promptConfirm } from "../stores/prompt";
import { toastError, showToast } from "../stores/toasts";
import { useI18n } from "../lib/i18n";
import { linkifyTerm } from "./ExternalLink";
import RowChevron from "./RowChevron";
import PackageDetails from "./PackageDetails";
import Notice from "./Notice";
import { noteboxInfo } from "../stores/notebox";
import { setTemplatesView, templatesView } from "../stores/templates-panel";

// The Typst Universe registry, deep-linked to the kind shown in each tab.
const UNIVERSE_TEMPLATES_URL = "https://typst.app/universe/search/?kind=templates";
const UNIVERSE_PACKAGES_URL = "https://typst.app/universe/search/?kind=packages";

const TemplatesPanel: Component = () => {
  const t = useI18n();
  const [showHelp, setShowHelp] = createSignal(false);

  // Tied to the notebox: opening or switching one refetches through
  // noteboxInfo(). Changes (adding or deleting a scaffold, installing or
  // removing a package) call refresh(), which calls each resource's refetch(),
  // as LeftSidebar does.
  const [scaffolds, { refetch: refetchScaffolds }] = createResource(
    () => noteboxInfo(),
    async () => ipc.listScaffoldEntries(),
  );
  const [packages, { refetch: refetchPackages }] = createResource(
    () => noteboxInfo(),
    async () => ipc.listInstalledPackages(),
  );
  // Packages with functions named like InkyCap's own, flagged on their rows.
  const [clashes] = createResource(
    () => packages(),
    (list) => ipc.listPackageNameClashes(list.map((p) => p.spec)).catch(() => ({})),
  );

  function refresh() {
    void refetchScaffolds();
    void refetchPackages();
    // Other views of the installed packages (the `/` menu) update too.
    document.dispatchEvent(new CustomEvent(PACKAGES_CHANGED_EVENT));
  }

  function templatePackages(): ipc.InstalledPackageEntry[] {
    return (packages() ?? []).filter((p) => p.kind === "template");
  }

  function libraryPackages(): ipc.InstalledPackageEntry[] {
    return (packages() ?? []).filter((p) => p.kind === "library");
  }

  // Show the sub-tab holding the open file: its scaffold, or the template or
  // package it belongs to.
  const openPackageSpec = () => {
    const path = activeNotePath();
    return path ? packageSpecOfFile(path) : null;
  };
  createEffect(() => {
    const path = activeNotePath();
    if (!path) return;
    if (isScaffoldFile(path)) {
      setTemplatesView("scaffolds");
      return;
    }
    const spec = packageSpecOfFile(path);
    const pkg = spec ? (packages() ?? []).find((p) => p.spec === spec) : undefined;
    if (pkg) setTemplatesView(pkg.kind === "template" ? "templates" : "packages");
  });

  function openScaffold(entry: ipc.TemplateEntry) {
    openTab(
      { type: "file", title: `${entry.name}.typ`, path: entry.path },
      { forceNewTab: false },
    );
  }

  function openPackageManifest(pkg: ipc.InstalledPackageEntry) {
    const toml = `${pkg.install_dir}/typst.toml`;
    openTab(
      { type: "file", title: `${pkg.name}/typst.toml`, path: toml },
      { forceNewTab: false },
    );
  }

  async function newScaffold() {
    const name = await promptText({
      title: t("templates.prompt.newScaffold.title"),
      label: t("templates.prompt.newScaffold.label"),
      placeholder: "daily-note",
      hint: t("templates.prompt.newScaffold.hint"),
      confirmLabel: t("common.create"),
    });
    if (!name) return;
    try {
      const path = await ipc.createScaffold(name);
      refresh();
      openTab(
        { type: "file", title: `${name}.typ`, path },
        { forceNewTab: false },
      );
    } catch (e) {
      toastError(t("templates.createScaffoldFailed"), e);
    }
  }

  async function installBySpec() {
    const spec = await promptText({
      title: t("templates.prompt.installSpec.title"),
      label: t("templates.prompt.installSpec.label"),
      placeholder: "@preview/cetz:0.2.0",
      hint: t("templates.prompt.installSpec.hint"),
      confirmLabel: t("templates.install"),
    });
    if (!spec) return;
    try {
      const result = await ipc.installTypstPackageBySpec(spec);
      showToast(
        "success",
        t("templates.installed", { spec: result.spec, files: result.files_written }),
      );
      refresh();
    } catch (e) {
      toastError(t("templates.installFailed"), e);
    }
  }

  async function installFromFile() {
    const { open: openDialog } = await import("@tauri-apps/plugin-dialog");
    const { homeDirDefault } = await import("../lib/dialog-defaults");
    // This only picks the archive to read; the backend decides where it's
    // installed. The archive is somewhere on the computer, so start at home.
    const path = await openDialog({
      title: t("templates.prompt.installFromFile.title"),
      defaultPath: await homeDirDefault(),
      // Tauri filter extensions match the final dot-segment only — `tar.gz`
      // wouldn't match. List `gz`+`tgz`; backend validates actual shape.
      filters: [{ name: t("templates.prompt.tarball"), extensions: ["gz", "tgz"] }],
    });
    if (!path) return;
    try {
      const result = await ipc.installTypstPackageFromFile(path as string);
      showToast(
        "success",
        t("templates.installed", { spec: result.spec, files: result.files_written }),
      );
      refresh();
    } catch (e) {
      toastError(t("templates.installFailed"), e);
    }
  }

  async function newLocalPackage(asTemplate: boolean) {
    const placeholder = asTemplate ? "letter-layout" : "my-utils";
    const spec = await promptText({
      title: asTemplate ? t("templates.prompt.newLocalTemplate.title") : t("templates.prompt.newLocalPackage.title"),
      label: t("templates.prompt.newLocal.label"),
      placeholder,
      hint: t("templates.prompt.newLocal.hint", { placeholder }),
      confirmLabel: t("common.create"),
    });
    if (!spec) return;
    try {
      const result = await ipc.createLocalPackage(spec, asTemplate);
      showToast("success", `Created ${result.spec}`);
      refresh();
      const filename = result.entrypoint_path.split(/[\\/]/).pop() ?? "lib.typ";
      openTab(
        { type: "file", title: filename, path: result.entrypoint_path },
        { forceNewTab: false },
      );
    } catch (e) {
      toastError(
        asTemplate ? t("templates.createTemplateFailed") : t("templates.createPackageFailed"),
        e,
      );
    }
  }

  function namespaceLabel(
    namespace: string,
    kind: "template" | "library",
  ): string {
    if (namespace === "preview") return t("templates.ns.universe");
    if (namespace === "local") {
      return kind === "template" ? t("templates.ns.yourTemplate") : t("templates.ns.yourPackage");
    }
    return `@${namespace}`;
  }

  // A heading and bulleted list, ending "…and N more" when `total` is larger.
  // `promptConfirm` keeps newlines, so this goes straight into the message.
  function depsBlock(heading: string, items: string[], total: number): string {
    const lines = items.map((i) => `• ${i}`);
    if (total > items.length) {
      lines.push(t("templates.deps.andMore", { count: total - items.length }));
    }
    return `${heading}\n${lines.join("\n")}`;
  }

  async function deleteScaffold(entry: ipc.TemplateEntry) {
    // Defense-in-depth: the button is hidden for system scaffolds, and the
    // backend refuses them too.
    if (entry.builtin) return;

    // Only creation rules use a scaffold (`scaffold_path`); notes don't after
    // creation. The list is short, so all are shown. A rule copes with a
    // missing scaffold, so this warns rather than blocks.
    let dependentRules: string[] = [];
    try {
      const rules = await ipc.listCreationRules();
      dependentRules = rules
        .filter((r) => r.scaffold_path.replace(/\.typ$/, "") === entry.name)
        .map((r) => r.name);
    } catch {
      // If rules can't be loaded, fall through to a plain confirm.
    }

    let message = t("templates.deleteScaffoldConfirm", { name: entry.name });
    if (dependentRules.length > 0) {
      message +=
        "\n\n" +
        depsBlock(
          t("templates.deleteScaffoldRulesHeading"),
          dependentRules,
          dependentRules.length,
        ) +
        "\n\n" +
        t("templates.deleteScaffoldRulesNote");
    }

    const ok = await promptConfirm({
      title: t("templates.deleteScaffoldTitle"),
      message,
      confirmLabel: t("common.delete"),
      cancelLabel: t("common.cancel"),
      danger: true,
    });
    if (!ok) return;
    try {
      await ipc.deleteScaffold(entry.name);
      showToast("success", t("templates.scaffoldDeleted", { name: entry.name }));
      refresh();
    } catch (e) {
      toastError(t("templates.scaffoldDeleteFailed"), e);
    }
  }

  async function uninstall(pkg: ipc.InstalledPackageEntry) {
    // Warn-and-allow: surface what imports this exact version, but never block.
    let message = t("templates.uninstallConfirm", { spec: pkg.spec });
    try {
      const deps = await ipc.findPackageDependents(pkg.spec);
      if (deps.rules.length > 0) {
        message +=
          "\n\n" +
          depsBlock(
            t("templates.uninstallRulesHeading"),
            deps.rules,
            deps.rules.length,
          );
      }
      if (deps.note_total > 0) {
        message +=
          "\n\n" +
          depsBlock(
            t("templates.uninstallNotesHeading"),
            deps.notes,
            deps.note_total,
          ) +
          "\n\n" +
          t("templates.uninstallNotesNote");
      }
    } catch {
      // If the scan fails, fall back to the plain confirm message.
    }

    const ok = await promptConfirm({
      title: t("templates.uninstallTitle", { spec: pkg.spec }),
      message,
      confirmLabel: t("common.uninstall"),
      cancelLabel: t("common.cancel"),
      danger: true,
    });
    if (!ok) return;
    try {
      await ipc.uninstallTypstPackage(pkg.spec);
      showToast("success", t("templates.uninstalled", { spec: pkg.spec }));
      refresh();
    } catch (e) {
      toastError(t("templates.uninstallFailed"), e);
    }
  }

  function copyImport(text: string) {
    navigator.clipboard.writeText(text).then(
      () => showToast("info", t("templates.importCopied")),
      (err) => toastError(t("templates.copyFailed"), err),
    );
  }

  function packageImportLine(pkg: ipc.InstalledPackageEntry): string {
    return `#import "${pkg.spec}": *`;
  }

  async function openPackageFolder(pkg: ipc.InstalledPackageEntry) {
    try {
      await ipc.showInExplorer(pkg.install_dir);
    } catch (err) {
      toastError(t("common.showInFileManagerFailed"), err);
    }
  }

  // One installed template or package; the two tabs differ only in icon and
  // wording, both taken from `pkg.kind`. The caret shows its details below.
  function packageRow(pkg: ipc.InstalledPackageEntry) {
    const [expanded, setExpanded] = createSignal(false);
    const [clashShown, setClashShown] = createSignal(false);
    const clashingNames = () => (clashes() as Record<string, string[]> | undefined)?.[pkg.spec] ?? [];
    const folderTitle =
      pkg.kind === "template"
        ? t("templates.openTemplateFolder")
        : t("templates.openPackageFolder");
    return (
      <div>
        <div
          data-list-item
          class="sidebar-item templates-pane__item"
          classList={{ "sidebar-item--active": openPackageSpec() === pkg.spec }}
          onClick={() => openPackageManifest(pkg)}
          title={t("templates.openManifest")}
        >
          <RowChevron
            expanded={expanded()}
            onToggle={() => {
              setExpanded((v) => !v);
              setClashShown(false);
            }}
          />
          <span class="sidebar-item__icon">
            {pkg.kind === "template" ? <Layers2 size={12} /> : <Box size={12} />}
          </span>
          <span class="sidebar-item__label">
            {pkg.name}{" "}
            <span class="templates-panel__version">{pkg.version}</span>
          </span>
          <Show when={clashingNames().length > 0}>
            <button
              class="templates-panel__item-icon templates-panel__item-icon--attention"
              classList={{ "is-active": clashShown() }}
              onClick={(e) => {
                e.stopPropagation();
                setClashShown((v) => !v);
              }}
              title={t("templates.clashTitle", { names: clashingNames().join(", ") })}
              aria-label={t("templates.clashTitle", { names: clashingNames().join(", ") })}
              aria-expanded={clashShown()}
            >
              <CircleAlert size={13} />
            </button>
          </Show>
          <button
            class="templates-panel__item-icon"
            onClick={(e) => {
              e.stopPropagation();
              copyImport(packageImportLine(pkg));
            }}
            title={t("templates.copyTitle", { line: packageImportLine(pkg) })}
            aria-label={t("templates.copyTitle", { line: packageImportLine(pkg) })}
          >
            <Copy size={13} />
          </button>
          <button
            class="templates-panel__item-icon"
            onClick={(e) => {
              e.stopPropagation();
              void openPackageFolder(pkg);
            }}
            title={folderTitle}
            aria-label={folderTitle}
          >
            <FolderOpen size={13} />
          </button>
          <button
            class="templates-panel__item-icon templates-panel__item-icon--danger"
            onClick={(e) => {
              e.stopPropagation();
              uninstall(pkg);
            }}
            title={t("templates.uninstallTitle", { spec: pkg.spec })}
            aria-label={t("templates.uninstallTitle", { spec: pkg.spec })}
          >
            <Trash2 size={13} />
          </button>
        </div>
        <Show when={clashShown()}>
          <Notice tone="attention" class="templates-panel__clash">
            {t("templates.clashExplained", {
              name: pkg.name,
              names: clashingNames().join(", "),
              spec: pkg.spec,
              example: clashingNames()[0],
            })}
          </Notice>
        </Show>
        <Show when={expanded()}>
          <PackageDetails pkg={pkg} origin={namespaceLabel(pkg.namespace, pkg.kind)} />
        </Show>
      </div>
    );
  }

  function title(): string {
    switch (templatesView()) {
      case "scaffolds":
        return t("templates.title.scaffolds");
      case "templates":
        return t("templates.title.templates");
      case "packages":
        return t("templates.title.packages");
    }
  }

  return (
    <div class="left-sidebar__pane">
      <div class="left-sidebar__section-header templates-pane__header">
        <span class="templates-pane__title">{title()}</span>
        <div class="templates-pane__tabs" role="tablist">
          <button
            class={`ui-icon-btn${templatesView() === "scaffolds" ? " is-active" : ""}`}
            onClick={() => setTemplatesView("scaffolds")}
            role="tab"
            aria-selected={templatesView() === "scaffolds"}
            title={t("templates.title.scaffolds")}
            aria-label={t("templates.title.scaffolds")}
          >
            <Pyramid size={14} />
          </button>
          <button
            class={`ui-icon-btn${templatesView() === "templates" ? " is-active" : ""}`}
            onClick={() => setTemplatesView("templates")}
            role="tab"
            aria-selected={templatesView() === "templates"}
            title={t("templates.title.templates")}
            aria-label={t("templates.title.templates")}
          >
            <Layers2 size={14} />
          </button>
          <button
            class={`ui-icon-btn${templatesView() === "packages" ? " is-active" : ""}`}
            onClick={() => setTemplatesView("packages")}
            role="tab"
            aria-selected={templatesView() === "packages"}
            title={t("templates.title.packages")}
            aria-label={t("templates.title.packages")}
          >
            <Box size={14} />
          </button>
        </div>
        <div class="templates-pane__header-spacer" />
        <button
          class="ui-icon-btn"
          onClick={refresh}
          title={t("templates.refresh")}
          aria-label={t("templates.refresh")}
        >
          <RefreshCw size={14} />
        </button>
        <button
          class={`ui-icon-btn${showHelp() ? " is-active" : ""}`}
          onClick={() => setShowHelp((v) => !v)}
          title={showHelp() ? t("templates.hideHelp") : t("templates.showHelp")}
          aria-label={t("templates.toggleHelp")}
          aria-pressed={showHelp()}
        >
          <Info size={14} />
        </button>
      </div>

      <div class="templates-pane__actions">
        <Show when={templatesView() === "scaffolds"}>
          <button
            class="templates-panel__new-btn"
            onClick={newScaffold}
            title={t("templates.newScaffoldTitle")}
          >
            <Plus size={12} /> {t("templates.new")}
          </button>
        </Show>
        <Show when={templatesView() === "templates"}>
          <button
            class="templates-panel__new-btn"
            onClick={() => newLocalPackage(true)}
            title={t("templates.newLocalTemplateTitle")}
          >
            <Plus size={12} /> {t("templates.new")}
          </button>
          <button
            class="templates-panel__new-btn"
            onClick={installBySpec}
            title={t("templates.installBySpecTitle")}
          >
            <Download size={12} /> {t("templates.install")}
          </button>
          <button
            class="templates-panel__new-btn"
            onClick={installFromFile}
            title={t("templates.installFromFileTitle")}
          >
            <FolderInput size={12} /> {t("templates.fromFile")}
          </button>
        </Show>
        <Show when={templatesView() === "packages"}>
          <button
            class="templates-panel__new-btn"
            onClick={() => newLocalPackage(false)}
            title={t("templates.newLocalPackageTitle")}
          >
            <Plus size={12} /> {t("templates.new")}
          </button>
          <button
            class="templates-panel__new-btn"
            onClick={installBySpec}
            title={t("templates.installBySpecTitle")}
          >
            <Download size={12} /> {t("templates.install")}
          </button>
          <button
            class="templates-panel__new-btn"
            onClick={installFromFile}
            title={t("templates.installFromFileTitle")}
          >
            <FolderInput size={12} /> {t("templates.fromFile")}
          </button>
        </Show>
      </div>

      <Show when={showHelp()}>
        <div class="templates-pane__help">
          <Show when={templatesView() === "scaffolds"}>
            <p>
              {t("templates.help.scaffoldsBefore")} <code>{`{{title}}`}</code>,{" "}
              <code>{`{{date}}`}</code>, <code>{`{{zid}}`}</code>
              {t("templates.help.scaffoldsAfter")}
            </p>
          </Show>
          <Show when={templatesView() === "templates"}>
            <p>
              {t("templates.help.templates1")} <code>{"typst.toml"}</code> {t("templates.help.templates2")}{" "}
              <code>{"[template]"}</code>{t("templates.help.templates3")}
            </p>
          </Show>
          <Show when={templatesView() === "packages"}>
            <p>
              {t("templates.help.packages1")}{" "}
              <code>{'#import "@preview/name:version": *'}</code>{t("templates.help.packages2")}{" "}
              <code>{".inkycap/packages/<ns>/<name>/<version>/"}</code>
              .
            </p>
          </Show>
        </div>
      </Show>

      <div
        class="templates-pane__body left-sidebar__pane-body"
        ref={attachListNav}
        aria-label={t("templates.title")}
      >
        <Show when={templatesView() === "scaffolds"}>
          <Show
            when={!scaffolds.loading && (scaffolds() ?? []).length > 0}
            fallback={
              <Show when={!scaffolds.loading}>
                <p class="sidebar-hint">
                  {t("templates.empty.scaffoldsBefore")} <b>{t("templates.new")}</b> {t("templates.empty.scaffoldsAfter")}
                </p>
              </Show>
            }
          >
            <For each={scaffolds()}>
              {(entry) => (
                <div
                  data-list-item
                  class="sidebar-item templates-pane__item"
                  classList={{ "sidebar-item--active": pathEquals(activeNotePath(), entry.path) }}
                  onClick={() => openScaffold(entry)}
                  title={t("templates.openScaffold")}
                >
                  <span class="sidebar-item__icon">
                    <Pyramid size={12} />
                  </span>
                  <span class="sidebar-item__label">{entry.name}</span>
                  <Show when={!entry.builtin}>
                    <button
                      class="templates-panel__item-icon templates-panel__item-icon--danger"
                      onClick={(e) => {
                        e.stopPropagation();
                        deleteScaffold(entry);
                      }}
                      title={t("templates.deleteScaffoldAria", { name: entry.name })}
                      aria-label={t("templates.deleteScaffoldAria", { name: entry.name })}
                    >
                      <Trash2 size={13} />
                    </button>
                  </Show>
                </div>
              )}
            </For>
          </Show>
        </Show>

        <Show when={templatesView() === "templates"}>
          <Show
            when={!packages.loading && templatePackages().length > 0}
            fallback={
              <Show when={!packages.loading}>
                <p class="sidebar-hint">
                  {linkifyTerm(t("templates.empty.templatesBefore"), "Typst Universe", UNIVERSE_TEMPLATES_URL)} <code>{"@preview/charged-ieee:0.1.0"}</code>{t("templates.empty.templatesAfter")}
                </p>
              </Show>
            }
          >
            <For each={templatePackages()}>
              {(pkg) => packageRow(pkg)}
            </For>
          </Show>
        </Show>

        <Show when={templatesView() === "packages"}>
          <Show
            when={!packages.loading && libraryPackages().length > 0}
            fallback={
              <Show when={!packages.loading}>
                <p class="sidebar-hint">
                  {linkifyTerm(t("templates.empty.packages1"), "Typst Universe", UNIVERSE_PACKAGES_URL)}{" "}
                  <code>{"@preview/cetz:0.2.0"}</code> {t("templates.empty.packages2")}{" "}
                  <code>{"@preview/codly:1.0.0"}</code> {t("templates.empty.packages3")}
                </p>
              </Show>
            }
          >
            <For each={libraryPackages()}>
              {(pkg) => packageRow(pkg)}
            </For>
          </Show>
        </Show>
      </div>
    </div>
  );
};

export default TemplatesPanel;
