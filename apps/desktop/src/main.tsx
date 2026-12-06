import { QueryClientProvider } from '@tanstack/react-query';
import { queryClient } from '~/lib/query-client';
import { log } from '@acme/observability/log';
import { StrictMode, useCallback, useState } from 'react';


import '@acme/ui/globals.css';
import '~/styles/fonts.css';

import { createRouter, RouterProvider } from '@tanstack/react-router';
import ReactDOM from 'react-dom/client';

import { AppLauncher } from '~/components/app-launcher';
import { FullscreenDetector } from '~/components/fullscreen-detector';
import { GeckoBarRecordingVisibility } from '~/components/gecko-bar-recording-visibility';
import { GeckoBarWindow } from '~/components/gecko-bar-window';
import { appLifecycle } from '~/lib/app-lifecycle';
import { setNavigator } from '~/lib/router';
import { isGeckoBarWindow } from '~/lib/window-detection';
import { routeTree } from '~/routeTree.gen';
import { useSettingsStore } from '~/stores/settings.store';
import { ThemeProvider } from './providers/theme';

const router = createRouter({ routeTree });

// Expose navigation for non-React modules (e.g., network layer)
setNavigator((opts) => router.navigate(opts as never));

// Register the router instance for type safety
declare module '@tanstack/react-router' {
  // biome-ignore lint/nursery/useConsistentTypeDefinitions: TanStack Router types
  interface Register {
    router: typeof router;
  }
}

function InnerApp() {
  const settings = useSettingsStore((state) => state.settings);
  return (
    <>
      <FullscreenDetector
        enabled={
          settings.general.showGeckoBar &&
          settings.general.hideGeckoOnFullscreen
        }
        geckoBarEnabled={settings.general.showGeckoBar}
      />
      <GeckoBarRecordingVisibility />
      <RouterProvider router={router} />
    </>
  );
}

function App() {
  const [isAppReady, setIsAppReady] = useState(false);
  const handleReady = useCallback(() => setIsAppReady(true), []);
  const isGeckoBar = isGeckoBarWindow();

  // If this is the gecko bar window, render the gecko bar app with essential initialization
  if (isGeckoBar) {
    return <GeckoBarWindow />;
  }

  // Otherwise, this is the main window
  if (!isAppReady) {
    return <AppLauncher onReady={handleReady} />;
  }

  return <InnerApp />;
}

// Initialize core systems BEFORE React starts (but only for main window)
async function initializeApp() {
  // Skip initialization entirely if this is the gecko bar window
  if (isGeckoBarWindow()) {
    log.info(
      '[Main] 🎨 Gecko bar window detected, skipping core initialization'
    );
    return;
  }

  try {
    log.info(
      '[Main] 🚀 Starting core systems initialization (main window only)...'
    );

    // Initialize core systems (but NOT updates - those need UI feedback)
    await appLifecycle.initializeCoreSystemsOnce();

    // Schedule periodic update checks every 12 hours
    appLifecycle.schedulePeriodicChecks(12 * 60 * 60 * 1000);

    log.info('[Main] ✅ Core systems initialization complete');
  } catch (error) {
    log.error(error, '[Main] ❌ Core systems initialization failed:');
    // Continue with React startup even if initialization fails
  }
}

// Render the app
const rootElement = document.getElementById('root');

if (!rootElement) {
  throw new Error('Root not in body');
}

if (!rootElement.innerHTML) {
  // Run app initialization, then start React
  initializeApp()
    .then(() => {
      log.info('[Main] 🎨 Starting React application...');

      const root = ReactDOM.createRoot(rootElement);
      root.render(
        <StrictMode>
          <QueryClientProvider client={queryClient}>
            <ThemeProvider><App /></ThemeProvider>
          </QueryClientProvider>
        </StrictMode>
      );
    })
    .catch((error) => {
      log.error(error, '[Main] Failed to initialize app:');

      // Still start React even if initialization fails
      const root = ReactDOM.createRoot(rootElement);
      root.render(
        <StrictMode>
          <QueryClientProvider client={queryClient}>
            <ThemeProvider><App /></ThemeProvider>
          </QueryClientProvider>
        </StrictMode>
      );
    });
}
