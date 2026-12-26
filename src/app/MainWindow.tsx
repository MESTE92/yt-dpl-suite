import { useCallback, useEffect, useRef, useState } from "react";
import { useBackend } from "../backend/BackendContext";
import { toErrorCode } from "../backend/errors";
import type { AppSnapshot, DownloadRequest, Settings } from "../backend/types";
import { Toast } from "../components/Toast";
import { TOOL_DETAILS } from "../components/toolDetails";
import { fillText, shortenHomeFolder } from "../i18n/format";
import { TranslationContext, TRANSLATIONS } from "../i18n/TranslationContext";
import { Sidebar, type PageId } from "../layout/Sidebar";
import { TitleBar } from "../layout/TitleBar";
import { CompletedPage } from "../pages/completed/CompletedPage";
import { DownloadPage } from "../pages/download/DownloadPage";
import { QueuePage } from "../pages/queue/QueuePage";
import { SettingsPage } from "../pages/settings/SettingsPage";
import { SetupPage } from "../pages/setup/SetupPage";
import { needsSetup } from "./setupState";
import type { BackendNotifications } from "./useBackendData";
import { useDocumentAppearance } from "./useDocumentAppearance";
import { useSettings } from "./useSettings";
import { useToast } from "./useToast";
import { useVideoPreview } from "./useVideoPreview";

interface MainWindowProps {
  snapshot: AppSnapshot;
  notificationsRef: React.RefObject<BackendNotifications>;
}

/** Verbindet Seiten, Einstellungen und Hinweise miteinander. */
export function MainWindow({ snapshot, notificationsRef }: MainWindowProps) {
  const backend = useBackend();
  const { library, tools, defaultSettings, homeFolder } = snapshot;
  const { settings, hasUnsavedChanges, changeSettings, saveSettings } = useSettings(
    snapshot.settings,
  );
  const { toast, showToast } = useToast();
  const videoPreview = useVideoPreview();
  const [currentPage, setCurrentPage] = useState<PageId>("download");
  const [isSettingUp, setIsSettingUp] = useState(() => needsSetup(false, tools));
  const mainArea = useRef<HTMLElement>(null);
  const text = TRANSLATIONS[settings.language];
  const displayFolder = shortenHomeFolder(settings.downloadFolder, homeFolder);
  useDocumentAppearance(settings);

  const isSetupNeeded = needsSetup(isSettingUp, tools);
  if (isSetupNeeded !== isSettingUp) {
    setIsSettingUp(isSetupNeeded);
    setCurrentPage("download");
  }

  /** Führt einen Befehl aus und erklärt einen Fehler als Hinweis. */
  const runCommand = useCallback(
    async (command: () => Promise<unknown>, successText?: string) => {
      try {
        await command();
        if (successText) showToast(successText);
      } catch (error) {
        const { title, body } = text.errors[toErrorCode(error)];
        showToast(`${title}. ${body}`, "error");
      }
    },
    [showToast, text],
  );

  useEffect(() => {
    notificationsRef.current = {
      onDownloadFinished: (title) =>
        showToast(fillText(text.toasts.finished, { title }), "success"),
      onToolUpdated: (tool) =>
        showToast(fillText(text.toasts.toolUpdated, { tool: TOOL_DETAILS[tool].name }), "success"),
    };
  }, [notificationsRef, showToast, text]);

  // Außerhalb der Einstellungen wird jede Änderung sofort still gespeichert.
  useEffect(() => {
    if (hasUnsavedChanges && currentPage !== "settings") {
      void runCommand(() => saveSettings(settings));
    }
  }, [currentPage, hasUnsavedChanges, runCommand, saveSettings, settings]);

  // Verschwindet das fokussierte Element, geht es bei der Überschrift weiter.
  useEffect(() => {
    if (document.activeElement === document.body) {
      mainArea.current?.querySelector("h1")?.focus();
    }
    mainArea.current?.scrollTo?.(0, 0);
  }, [currentPage, isSettingUp]);

  function navigate(page: PageId) {
    if (currentPage === "settings" && page !== "settings" && hasUnsavedChanges) {
      showToast(text.toasts.settingsSaved, "success");
    }
    setCurrentPage(page);
  }

  async function changeFolder() {
    await runCommand(async () => {
      const downloadFolder = await backend.chooseDownloadFolder();
      if (downloadFolder === null) return;
      changeSettings({ downloadFolder });
      showToast(text.toasts.folderChanged);
    });
  }

  async function resetSettings() {
    const resetValues: Settings = { ...defaultSettings, language: settings.language };
    changeSettings(resetValues);
    await runCommand(async () => {
      await saveSettings(resetValues);
      showToast(text.toasts.settingsReset, "success");
    });
  }

  async function startDownload(request: DownloadRequest) {
    await runCommand(async () => {
      const title = await backend.enqueueDownload(request);
      videoPreview.discardPreview();
      setCurrentPage("queue");
      showToast(fillText(text.toasts.added, { title }), "success");
    });
  }

  /** Zeigt genau eine Seite, je nach Auswahl in der Seitenleiste. */
  function renderPage() {
    switch (currentPage) {
      case "download":
        return (
          <DownloadPage
            videoPreview={videoPreview}
            settings={settings}
            isDownloading={library.queue.some(({ status }) => status === "downloading")}
            onSettingsChange={changeSettings}
            onStartDownload={startDownload}
          />
        );
      case "queue":
        return (
          <QueuePage
            queue={library.queue}
            onPause={(id) => void runCommand(() => backend.pauseDownload(id))}
            onRestart={(id) => void runCommand(() => backend.restartDownload(id))}
            onCancel={(id) => void runCommand(() => backend.cancelDownload(id))}
            onPauseAll={() => void runCommand(() => backend.pauseAllDownloads())}
            onResumeAll={() => void runCommand(() => backend.resumeAllDownloads())}
          />
        );
      case "completed":
        return (
          <CompletedPage
            completed={library.completed}
            language={settings.language}
            onPlay={(id) =>
              void runCommand(() => backend.playCompleted(id), text.toasts.openingFile)
            }
            onReveal={(id) =>
              void runCommand(() => backend.revealCompleted(id), text.toasts.openingFolder)
            }
            onRemove={(id) =>
              void runCommand(() => backend.removeCompleted(id), text.toasts.removed)
            }
            onClear={() => void runCommand(() => backend.clearCompleted(), text.toasts.listCleared)}
          />
        );
      case "settings":
        return (
          <SettingsPage
            settings={settings}
            displayFolder={displayFolder}
            hasUnsavedChanges={hasUnsavedChanges}
            tools={tools}
            onChange={changeSettings}
            onChangeFolder={() => void changeFolder()}
            onSave={() =>
              void runCommand(async () => {
                await saveSettings(settings);
                showToast(text.toasts.settingsSaved, "success");
              })
            }
            onReset={() => void resetSettings()}
            onCheckForUpdates={() => void runCommand(() => backend.checkForUpdates())}
            onOpenWebsite={(tool) => void runCommand(() => backend.openToolWebsite(tool))}
          />
        );
    }
  }

  return (
    <TranslationContext value={text}>
      <TitleBar
        language={settings.language}
        onLanguageChange={(language) => changeSettings({ language })}
      />
      <div className="window__body">
        {!isSettingUp && (
          <Sidebar
            currentPage={currentPage}
            library={library}
            displayFolder={displayFolder}
            onNavigate={navigate}
            onChangeFolder={() => void changeFolder()}
          />
        )}
        <main ref={mainArea} className="main-area">
          {isSettingUp ? (
            <SetupPage
              tools={tools}
              onRetry={() => void runCommand(() => backend.checkForUpdates())}
            />
          ) : (
            renderPage()
          )}
        </main>
      </div>
      <Toast toast={toast} />
    </TranslationContext>
  );
}
