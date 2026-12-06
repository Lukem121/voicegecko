/** biome-ignore-all lint/style/useReadonlyClassProperties: it is? */
import { log } from '@acme/observability/log';
import { checkForAppUpdate } from '~/lib/check-app-update';

import { dictionaryService } from '~/services/dictionary.service';
import { storeRegistry } from '~/stores/store-registry';
import { useUpdateStore } from '~/stores/update.store';
import { initializeModelBootstrapListeners } from './model-bootstrap';
import { initializeTauriEvents } from './tauri-events';

/**
 * Global app lifecycle manager
 * Handles app-wide concerns that should happen once, not per React component
 */
class AppLifecycleManager {
  private static instance: AppLifecycleManager;
  private hasCheckedForUpdates = false;
  private isInitialized = false;
  private updatePromise: Promise<void> | null = null;

  private constructor() {}

  static getInstance(): AppLifecycleManager {
    if (!AppLifecycleManager.instance) {
      AppLifecycleManager.instance = new AppLifecycleManager();
    }
    return AppLifecycleManager.instance;
  }

  /**
   * Check for updates ONCE when the app starts
   * Multiple calls to this method will return the same promise
   */
  async checkForUpdatesOnce(): Promise<void> {
    // If already checking, return the existing promise
    if (this.updatePromise) {
      log.info(
        '[AppLifecycle] ✅ Update check already in progress, returning existing promise'
      );
      return this.updatePromise;
    }

    // If already checked, return immediately with current status
    if (this.hasCheckedForUpdates) {
      log.info('[AppLifecycle] ✅ Updates already checked');
      return;
    }

    // Create and store the promise for this update check
    this.updatePromise = this.performUpdateCheck();

    try {
      await this.updatePromise;
    } finally {
      // Clear the promise when done (success or failure)
      this.updatePromise = null;
    }
  }

  /**
   * Perform the actual update check - only called once
   */
  private async performUpdateCheck(): Promise<void> {
    this.hasCheckedForUpdates = true;

    try {
      const { isAirGapMode } = await import('./air-gap');
      if (await isAirGapMode()) {
        log.info('[AppLifecycle] Privacy mode on — skipping update check');
        return;
      }

      log.info('[AppLifecycle] 🔍 Performing one-time update check...');

      const update = await checkForAppUpdate();
      if (!update) {
        log.info('[AppLifecycle] ✅ No updates available');
        try {
          useUpdateStore.getState().setAvailable(null);
          useUpdateStore.getState().setLastCheckedNow();
        } catch (e) {
          log.debug('[AppLifecycle] update store not ready', e as unknown);
        }
        return;
      }

      // Do not auto-install on launch. Record availability and continue startup.
      log.info(
        '[AppLifecycle] 🎉 Update available (deferred):',
        update.version
      );

      try {
        useUpdateStore.getState().setAvailable({ version: update.version });
        useUpdateStore.getState().setLastCheckedNow();
      } catch (e) {
        log.debug('[AppLifecycle] update store not ready', e as unknown);
      }
    } catch (error) {
      // Don't throw - app should continue even if updates fail
      log.error(error, '[AppLifecycle] ❌ Update check failed:');
      log.info('[AppLifecycle] 🚀 Continuing with app startup...');
    }
  }

  /**
   * Schedule periodic update checks while the app is running
   * intervalMs default: 12 hours
   */
  schedulePeriodicChecks(intervalMs = 12 * 60 * 60 * 1000): void {
    const run = async () => {
      try {
        // Re-use the same check logic but do not auto-install
        await this.performUpdateCheck();
      } catch (e) {
        log.warn(e, '[AppLifecycle] Periodic update check failed:');
      }
    };

    // First periodic run happens after interval to avoid duplicate with launch check
    setInterval(run, intervalMs);
  }

  /**
   * Initialize core app systems ONCE
   * This runs independently of React but can be called safely multiple times
   */
  async initializeCoreSystemsOnce(): Promise<void> {
    if (this.isInitialized) {
      log.info('[AppLifecycle] ✅ Core systems already initialized, skipping');
      return;
    }

    log.info('[AppLifecycle] 🚀 Initializing core systems...');

    try {
      // Initialize stores
      log.info('[AppLifecycle] 🗄️ Initializing stores...');
      await storeRegistry.initializeAll();

      // Initialize Tauri event listeners (only for main window)
      log.info('[AppLifecycle] 📡 Initializing event listeners...');
      await initializeTauriEvents({ isGeckoBar: false });
      await initializeModelBootstrapListeners();

      this.isInitialized = true;
      log.info('[AppLifecycle] ✅ Core systems initialized successfully');

      // Post-initialization optimizations (non-blocking)
      this.runPostInitializationTasks().catch((error) => {
        log.warn(error, '[AppLifecycle] Post-initialization tasks failed:');
      });
    } catch (error) {
      log.error(error, '[AppLifecycle] ❌ Failed to initialize core systems:');

      throw error;
    }
  }

  /**
   * Run non-critical post-initialization tasks
   */
  private async runPostInitializationTasks(): Promise<void> {
    // Prefetch dictionary prompt for faster dictations
    try {
      await dictionaryService.prefetchDictionaryPrompt();
      log.info('[AppLifecycle] Dictionary prompt prefetched successfully');
    } catch (error) {
      log.warn(error, '[AppLifecycle] Failed to prefetch dictionary prompt:');
    }

  }
}

// Export singleton instance
export const appLifecycle = AppLifecycleManager.getInstance();
