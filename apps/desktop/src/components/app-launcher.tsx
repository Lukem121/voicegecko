import { log } from '@acme/observability/log';
import { invoke } from '@tauri-apps/api/core';
import { Loader2 } from 'lucide-react';
import { useEffect } from 'react';

import { AuthTitleBar } from '~/components/auth-title-bar';
import { appLifecycle } from '~/lib/app-lifecycle';

export function AppLauncher({ onReady }: { onReady: () => void }) {
  useEffect(() => {
    let cancelled = false;
    void appLifecycle.checkForUpdatesOnce();

    async function showGeckoBar() {
      try {
        const config = await invoke<{ enabled: boolean }>('get_gecko_bar_config');
        if (!cancelled && config.enabled) {
          await invoke('show_gecko_bar');
        }
      } catch (error) {
        log.warn(error, '[AppLauncher] Could not show Gecko Bar');
      } finally {
        if (!cancelled) {
          onReady();
        }
      }
    }

    void showGeckoBar();
    return () => {
      cancelled = true;
    };
  }, [onReady]);

  return (
    <>
      <AuthTitleBar />
      <div className="flex h-screen items-center justify-center gap-2" role="status">
        <Loader2 aria-hidden className="h-4 w-4 animate-spin" />
        Starting VoiceGecko…
      </div>
    </>
  );
}
